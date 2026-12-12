#![cfg(feature = "pro")]
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{mail, workflow};

use app::actions::{account_deletion, tenancy};
use app::models::{OrganizationMembership, User};

async fn invite(app: &Application, owner: &User, org_id: i64, email: &str) -> String {
    let response = app
        .post(format!("/api/v1/organizations/{org_id}/invitations"))
        .acting_as(owner)
        .json(json!({ "email": email, "role": "member" }))
        .await;
    response.assert_ok();
    response.json()["token"]
        .as_str()
        .expect("token returned once")
        .to_string()
}

#[laravel::test]
async fn invited_user_can_accept_and_join(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitee = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    let token = invite(&app, &owner, organization.id, &invitee.email).await;

    app.post(format!("/invitations/{token}/accept"))
        .acting_as(&invitee)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await
        .assert_ok();

    let membership = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(organization.id) & OrganizationMembership::user_id.eq(invitee.id),
    )
    .await?;
    assert!(membership.is_some());

    // Second accept: token already used -> hidden.
    app.post(format!("/invitations/{token}/accept"))
        .acting_as(&invitee)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn invitation_for_another_email_is_forbidden(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    let token = invite(&app, &owner, organization.id, "someone-else@example.com").await;

    app.post(format!("/invitations/{token}/accept"))
        .acting_as(&stranger)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn unknown_tokens_are_hidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/invitations/not-a-real-token/accept")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn nobody_joins_an_organization_whose_owner_asked_to_be_erased(app: Application) -> laravel::Result<()> {
    let _workflows = workflow::fake();
    let _mail = mail::fake();
    let owner = User::factory().create().await?;
    let invitee = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    // The invitation is outstanding when its organization starts closing.
    let token = invite(&app, &owner, organization.id, &invitee.email).await;
    account_deletion::request(&owner).await?;

    app.post(format!("/invitations/{token}/accept"))
        .acting_as(&invitee)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await
        .assert_status(410);

    assert!(
        OrganizationMembership::first_where(
            OrganizationMembership::organization_id.eq(organization.id)
                & OrganizationMembership::user_id.eq(invitee.id)
        )
        .await?
        .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn an_organization_whose_owner_asked_to_be_erased_invites_nobody(app: Application) -> laravel::Result<()> {
    let _workflows = workflow::fake();
    let _mail = mail::fake();
    let owner = User::factory().create().await?;
    let admin = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    create!(OrganizationMembership {
        organization: &organization,
        user: &admin,
        role: "admin",
    })
    .await?;

    account_deletion::request(&owner).await?;

    app.post(format!("/api/v1/organizations/{}/invitations", organization.id))
        .acting_as(&admin)
        .json(json!({ "email": "someone@example.com", "role": "member" }))
        .await
        .assert_status(410);

    app.assert_database_count("organization_invitations", 0).await;

    Ok(())
}
