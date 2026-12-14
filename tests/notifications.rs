#![cfg(feature = "pro")]
use laravel::mail;
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

use app::actions::tenancy;
use app::jobs::send_invitation_email::SendInvitationEmail;
use app::mail::member_invited::MemberInvited;
use app::models::{Organization, OrganizationInvitation, User};

/// A pending invitation for `email` that expires in a week.
async fn invitation(organization: &Organization, email: &str) -> laravel::Result<OrganizationInvitation> {
    create!(OrganizationInvitation {
        organization,
        email: email,
        role: "member",
        token_hash: format!("hash-{email}"),
        expires_at: laravel::now().plus(7.days()).timestamp(),
    })
    .await
}

/// An owner, and their initial organization.
async fn owner_with_organization() -> laravel::Result<(User, Organization)> {
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    Ok((owner, organization))
}

#[laravel::test]
async fn invitation_email_job_sends_the_accept_link(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let mail = mail::fake();
    let (_, organization) = owner_with_organization().await?;
    let invitation = invitation(&organization, "invitee@example.com").await?;

    SendInvitationEmail {
        invitation_id: invitation.id,
        accept_url: "http://127.0.0.1:8000/invitations/token123/accept".to_string(),
        locale: "en-US".to_string(),
    }
    .handle()
    .await?;

    // The address, the organization and the role come from the invitation row.
    mail.assert_sent_where::<MemberInvited>(|sent| {
        sent.has_to("invitee@example.com")
            && sent.text().unwrap_or_default().contains("/invitations/token123/accept")
            && sent.text().unwrap_or_default().contains(&organization.name)
    });

    Ok(())
}

#[laravel::test]
async fn invitation_email_job_skips_invitations_that_can_no_longer_be_accepted(
    app: Application,
) -> laravel::Result<()> {
    let _ = &app;
    let mail = mail::fake();
    let (_, organization) = owner_with_organization().await?;
    let mut accepted = invitation(&organization, "accepted@example.com").await?;
    let mut expired = invitation(&organization, "expired@example.com").await?;
    let removed = invitation(&organization, "removed@example.com").await?;

    update!(accepted {
        accepted_at: Some(laravel::now().timestamp())
    })
    .await?;
    update!(expired {
        expires_at: laravel::now().minus(1.minutes()).timestamp()
    })
    .await?;
    let removed_id = removed.id;
    removed.delete().await?;

    for invitation_id in [accepted.id, expired.id, removed_id] {
        SendInvitationEmail {
            invitation_id,
            accept_url: "http://127.0.0.1:8000/invitations/token/accept".to_string(),
            locale: "en-US".to_string(),
        }
        .handle()
        .await?;
    }

    mail.assert_not_sent::<MemberInvited>();

    Ok(())
}

#[laravel::test]
async fn creating_an_invitation_dispatches_the_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (owner, organization) = owner_with_organization().await?;

    app.post(format!("/api/v1/organizations/{}/invitations", organization.id))
        .acting_as(&owner)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "email": "new-member@example.com", "role": "member" }))
        .await
        .assert_ok();

    // Queue runs sync in tests, so the dispatched job has already sent.
    mail.assert_sent_where::<MemberInvited>(|sent| sent.has_to("new-member@example.com"));

    Ok(())
}

#[laravel::test]
async fn the_queued_invitation_job_carries_the_invitation_not_the_address(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let (owner, organization) = owner_with_organization().await?;

    app.post(format!("/api/v1/organizations/{}/invitations", organization.id))
        .acting_as(&owner)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "email": "new-member@example.com", "role": "billing" }))
        .await
        .assert_ok();

    // A failed job keeps its payload for inspection, so it holds the
    // invitation's id and nothing that names the invitee.
    let pushed = queue.pushed::<SendInvitationEmail>();
    assert_eq!(pushed.len(), 1);
    let invitation = OrganizationInvitation::find(pushed[0].job().invitation_id)
        .await?
        .expect("the queued job names the invitation");
    assert_eq!(invitation.email, "new-member@example.com");
    assert_eq!(invitation.role, "billing");

    Ok(())
}

#[laravel::test]
async fn notification_center_is_per_user_and_marks_read(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app::actions::notify::notify_user(user.id, None, "Hello", "First notification").await?;

    let listed = app
        .get("/api/v1/notifications")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await;
    listed.assert_ok();
    let body = listed.json();
    assert_eq!(body["unread"], 1);
    let notification_id = body["notifications"][0]["id"].as_i64().unwrap();

    // Another user sees nothing and cannot mark it read.
    let foreign = app
        .get("/api/v1/notifications")
        .acting_as(&other)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await;
    assert_eq!(foreign.json()["unread"], 0);

    app.post(format!("/api/v1/notifications/{notification_id}/read"))
        .acting_as(&other)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await
        .assert_not_found();

    app.post(format!("/api/v1/notifications/{notification_id}/read"))
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await
        .assert_ok();

    let after = app
        .get("/api/v1/notifications")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await;
    assert_eq!(after.json()["unread"], 0);

    Ok(())
}

#[laravel::test]
async fn preferences_mute_operational_but_never_transactional(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/api/v1/notifications/preferences")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "category": "operational", "in_app": false, "mail": false }))
        .await
        .assert_ok()
        .assert_json(json!({ "in_app": false }));

    // Operational is muted by preference...
    assert!(!app::actions::notify::notify_categorized(user.id, None, "operational", "Muted", "body", None,).await?);

    // ...but transactional security notices always land.
    assert!(
        app::actions::notify::notify_categorized(
            user.id,
            None,
            app::actions::notify::TRANSACTIONAL,
            "Security notice",
            "body",
            None,
        )
        .await?
    );

    let listed = app
        .get("/api/v1/notifications")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await;
    assert_eq!(listed.json()["unread"], 1);

    Ok(())
}

#[laravel::test]
async fn dedupe_keys_record_a_notification_once(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let user = User::factory().create().await?;

    assert!(
        app::actions::notify::notify_categorized(user.id, None, "operational", "Once", "body", Some("evt-42"),).await?
    );
    assert!(
        !app::actions::notify::notify_categorized(user.id, None, "operational", "Once again", "body", Some("evt-42"),)
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn invitation_email_uses_the_inviters_locale(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let mail = mail::fake();
    let (_, organization) = owner_with_organization().await?;
    let invitation = invitation(&organization, "convidado@example.com").await?;

    SendInvitationEmail {
        invitation_id: invitation.id,
        accept_url: "http://127.0.0.1:8000/invitations/tok/accept".to_string(),
        locale: "pt-BR".to_string(),
    }
    .handle()
    .await?;

    mail.assert_sent_where::<MemberInvited>(|sent| {
        sent.mailable().locale == "pt-BR"
            && sent
                .text()
                .unwrap_or_default()
                .contains("Aceite o convite em até 7 dias")
    });

    Ok(())
}
