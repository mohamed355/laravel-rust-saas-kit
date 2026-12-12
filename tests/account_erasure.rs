#![cfg(feature = "pro")]
use laravel::feature::HasFeatures;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::workflow::Status;
use laravel::{mail, workflow};

use app::actions::{account_deletion, audit, data_export, notify, tenancy};
use app::config::privacy::Privacy;
use app::http::handlers::mfa::MFA_VERIFIED_KEY;
use app::mail::privacy::DeletionBlocked;
use app::models::{
    AiConversation, ApiKey, AppNotification, Organization, OrganizationInvitation, OrganizationMembership, Project,
    StoredFile, User, WebhookEndpoint,
};
use app::workflows::delete_account::DeleteAccount;

fn verified() -> serde_json::Value {
    serde_json::json!({ MFA_VERIFIED_KEY: true })
}

/// One value of each row of an exported set, in the order the export lists them.
fn column<'a>(set: &'a serde_json::Value, key: &str) -> Vec<&'a str> {
    set.as_array()
        .expect("a list")
        .iter()
        .map(|row| row[key].as_str().expect("a string"))
        .collect()
}

async fn grace_days() -> i64 {
    laravel::config().section::<Privacy>().account_deletion_grace_days
}

async fn add_member(organization: &Organization, user: &User, role: &str) -> laravel::Result<()> {
    create!(OrganizationMembership {
        organization,
        user,
        role,
    })
    .await?;

    Ok(())
}

/// The user's pending deletion request, as stored.
async fn requested_at(user_id: i64) -> laravel::Result<Timestamp> {
    User::find_or_fail(user_id)
        .await?
        .deletion_requested_at
        .ok_or_else(|| laravel::Error::msg("no deletion request"))
}

/// Starts an erasure run for `requested_at` and wakes it after the grace
/// period, as a worker would.
async fn erasure_after_grace(app: &Application, user_id: i64, requested_at: Timestamp) -> Status {
    let run = app.workflow(DeleteAccount { user_id, requested_at }).await;
    run.assert_sleeping();

    app.travel(grace_days().await.days());
    run.advance().await;

    run.info().expect("run kept by the store").status()
}

#[laravel::test]
async fn an_organization_shared_with_members_blocks_the_request(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    add_member(&organization, &User::factory().create().await?, "member").await?;

    app.get("/profile/privacy")
        .acting_as(&owner)
        .with_session(verified())
        .await
        .assert_ok()
        .assert_inertia()
        .component("Privacy/Index")
        .equals("blockers", json!([organization.name]));

    app.post("/profile/privacy/account")
        .from("/profile/privacy")
        .acting_as(&owner)
        .with_session(verified())
        .form([("current_password", "password"), ("confirmation", "DELETE")])
        .await
        .assert_redirect_back_with_errors(&["confirmation"]);

    assert!(User::find_or_fail(owner.id).await?.deletion_requested_at.is_none());

    Ok(())
}

#[laravel::test]
async fn an_organization_the_user_owns_alone_is_erased_with_the_account(app: Application) -> laravel::Result<()> {
    let _workflows = workflow::fake();
    let _mail = mail::fake();
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let user_id = owner.id;
    let project = create!(Project {
        name: "Solo",
        user: &owner
    })
    .await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    assert_eq!(
        Project::find_or_fail(project.id).await?.organization_id,
        Some(organization.id)
    );
    create!(StoredFile {
        organization: &organization,
        user: &owner,
        name: "solo.txt",
        storage_key: "tenants/solo/solo.txt",
        size_bytes: 4,
    })
    .await?;
    storage::put("tenants/solo/solo.txt", "solo").await?;

    account_deletion::request(&owner).await?;
    let requested_at = requested_at(user_id).await?;

    assert_eq!(
        erasure_after_grace(&app, user_id, requested_at).await,
        Status::Completed
    );

    assert!(User::find(user_id).await?.is_none());
    assert!(Organization::find(organization.id).await?.is_none());
    assert!(Project::find(project.id).await?.is_none());
    app.assert_database_count("organization_memberships", 0).await;
    // The user's uploads go with the organization, the blobs included.
    disk.assert_missing("tenants/solo/solo.txt").await;

    Ok(())
}

#[laravel::test]
async fn erasing_an_account_forgets_the_flags_stored_for_it(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let _workflows = workflow::fake();
    let _mail = mail::fake();
    let user = User::factory().create().await?;
    user.features().activate(app::features::early_access).await?;

    account_deletion::request(&user).await?;
    account_deletion::erase(user.id, requested_at(user.id).await?).await?;

    // Read in this context, which forgot the stored value along with the store.
    assert!(!user.features().active(app::features::early_access).await?);

    Ok(())
}

#[laravel::test]
async fn resources_in_an_organization_that_stays_go_to_its_owner(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let _workflows = workflow::fake();
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    let member = User::factory().create().await?;
    add_member(&organization, &member, "member").await?;
    let member_id = member.id;

    let project = create!(Project {
        name: "Handover",
        organization_id: Some(organization.id),
        user: &member,
    })
    .await?;
    let file = create!(StoredFile {
        organization: &organization,
        user: &member,
        name: "handover.txt",
        storage_key: "tenants/handover.txt",
        size_bytes: 4,
    })
    .await?;
    storage::put("tenants/handover.txt", "keep").await?;
    let endpoint = create!(WebhookEndpoint {
        organization: &organization,
        user: &member,
        url: "https://example.com/receive",
        secret_encrypted: &laravel::crypt::encrypt_string("whsec_test")?,
        events: None,
    })
    .await?;

    // Traces of the address inside other people's data.
    app.post(format!("/api/v1/organizations/{}/invitations", organization.id))
        .acting_as(&owner)
        .with_session(verified())
        .json(json!({ "email": member.email, "role": "member" }))
        .await
        .assert_ok();
    mail.assert_sent::<app::mail::member_invited::MemberInvited>();
    notify::notify_user(
        owner.id,
        Some(organization.id),
        "Invitation accepted",
        &format!("{} accepted the invitation to {}.", member.email, organization.name),
    )
    .await?;
    let notification = AppNotification::first_where(AppNotification::user_id.eq(owner.id))
        .await?
        .expect("owner notified");

    account_deletion::request(&member).await?;
    let requested_at = requested_at(member_id).await?;

    assert_eq!(
        erasure_after_grace(&app, member_id, requested_at).await,
        Status::Completed
    );

    assert!(User::find(member_id).await?.is_none());
    assert_eq!(Project::find_or_fail(project.id).await?.user_id, owner.id);
    assert_eq!(StoredFile::find_or_fail(file.id).await?.user_id, owner.id);
    assert_eq!(WebhookEndpoint::find_or_fail(endpoint.id).await?.user_id, owner.id);
    assert!(Organization::find(organization.id).await?.is_some());
    // A file that stays with the organization keeps its blob.
    disk.assert_exists("tenants/handover.txt").await;

    app.assert_database_count("organization_invitations", 0).await;
    assert_eq!(
        AppNotification::find_or_fail(notification.id).await?.body,
        Some(format!(
            "[e-mail removed] accepted the invitation to {}.",
            organization.name
        ))
    );

    Ok(())
}

#[laravel::test]
async fn a_blocker_that_appears_during_the_grace_period_stops_the_erasure(app: Application) -> laravel::Result<()> {
    let _workflows = workflow::fake();
    let mail = mail::fake();
    let owner = User::factory().create().await?;
    let user_id = owner.id;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    account_deletion::request(&owner).await?;
    let requested_at = requested_at(user_id).await?;

    // Someone joins while the request waits.
    add_member(&organization, &User::factory().create().await?, "member").await?;

    let run = app.workflow(DeleteAccount { user_id, requested_at }).await;
    run.assert_sleeping();
    app.travel(grace_days().await.days());
    run.advance().await;

    run.assert_step_ran("confirm deletion still requested");
    run.assert_failed_with("you still own an organization with other members");
    mail.assert_sent_where::<DeletionBlocked>(|sent| sent.has_to(owner.email.as_str()));

    // The request stays pending, so the user can withdraw it and try again.
    assert!(User::find_or_fail(user_id).await?.deletion_requested_at.is_some());
    assert!(Organization::find(organization.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn a_retry_after_the_confirmation_still_leaves_a_replaced_request_alone(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _workflows = workflow::fake();
    let _mail = mail::fake();
    let owner = User::factory().create().await?;
    let user_id = owner.id;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    // A directory stands where an upload is, so releasing the organization fails and the step waits
    // to be tried again.
    let key = "tenants/solo/solo.txt";
    storage::put(&format!("{key}/keep"), "solo").await?;
    create!(StoredFile {
        organization: &organization,
        user: &owner,
        name: "solo.txt",
        storage_key: key,
        size_bytes: 4,
    })
    .await?;

    account_deletion::request(&owner).await?;
    let first = requested_at(user_id).await?;

    let run = app
        .workflow(DeleteAccount {
            user_id,
            requested_at: first,
        })
        .await;
    app.travel(grace_days().await.days());
    run.advance().await;
    run.assert_retrying("release shared resources");

    // As the blocked notice tells them to: withdraw, then ask again.
    account_deletion::cancel(&owner).await?;
    account_deletion::request(&owner).await?;
    let second = requested_at(user_id).await?;
    assert!(second > first);

    storage::delete_directory(key).await?;
    // The worker tries the step again once its backoff has passed.
    app.travel(10.seconds());
    run.advance().await;

    run.assert_completed();
    let pending = User::find(user_id).await?.expect("the older run erased the account");
    assert_eq!(
        pending.deletion_requested_at,
        Some(second),
        "the older run erased the newer request"
    );
    assert!(
        Organization::find(organization.id).await?.is_some(),
        "the older run erased the organization"
    );
    app.assert_database_count("files", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_export_includes_the_organization_sets_without_secrets(app: Application) -> laravel::Result<()> {
    let _disk = laravel::storage::fake("local")?;
    let mail = mail::fake();
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    create!(Project {
        name: "Tenant Project",
        organization_id: Some(organization.id),
        user: &owner,
    })
    .await?;
    create!(WebhookEndpoint {
        organization: &organization,
        user: &owner,
        url: "https://example.com/receive",
        secret_encrypted: &laravel::crypt::encrypt_string("whsec_export_secret")?,
        events: None,
    })
    .await?;
    create!(OrganizationInvitation {
        organization: &organization,
        email: owner.email.clone(),
        role: "member",
        token_hash: "export-invitation-hash",
        expires_at: laravel::now().plus(1.days()).timestamp(),
    })
    .await?;
    owner.features().activate(app::features::beta_workflows).await?;

    app.post("/profile/privacy/exports")
        .from("/profile/privacy")
        .acting_as(&owner)
        .with_session(verified())
        .await
        .assert_redirect_back_without_errors();

    let export = app::models::DataExport::first_where(app::models::DataExport::user_id.eq(owner.id))
        .await?
        .expect("export requested");
    let response = app
        .get(format!("/profile/privacy/exports/{}", export.id))
        .acting_as(&owner)
        .with_session(verified())
        .await;
    response.assert_ok().assert_download("export.json");

    let body = response.text();
    let data: serde_json::Value = serde_json::from_str(&body)?;
    for set in [
        "memberships",
        "owned_organizations",
        "files",
        "api_keys",
        "notifications",
        "notification_preferences",
        "ai_conversations",
        "webhook_endpoints",
        "pending_invitations",
        "feature_flags",
        "data_exports",
    ] {
        assert!(data.get(set).is_some(), "the export has no `{set}` set");
    }
    assert_eq!(data["memberships"][0]["role"], "owner");
    assert_eq!(data["projects"].as_array().expect("projects list").len(), 1);
    assert_eq!(data["pending_invitations"][0]["organization"], organization.name);
    assert_eq!(data["webhook_endpoints"][0]["url"], "https://example.com/receive");
    // The flag an operator stored is in effect, the other one stays at its default.
    assert_eq!(data["feature_flags"]["beta_workflows"], true);
    assert_eq!(data["feature_flags"]["early_access"], false);

    for secret in [
        "password",
        "mfa_secret",
        "storage_key",
        "token_hash",
        "api_token",
        "whsec_export_secret",
        "export-invitation-hash",
    ] {
        assert!(!body.contains(secret), "the export leaks `{secret}`");
    }
    mail.assert_queued::<app::mail::privacy::ExportReady>();

    Ok(())
}

#[laravel::test]
async fn the_export_leaves_out_organizations_the_user_no_longer_belongs_to(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let user = User::factory().create().await?;
    let kept_owner = User::factory().create().await?;
    let left_owner = User::factory().create().await?;
    let kept = tenancy::ensure_initial_organization(&kept_owner).await?;
    // The user created things there and was removed from it since.
    let left = tenancy::ensure_initial_organization(&left_owner).await?;
    add_member(&kept, &user, "member").await?;

    for organization in [&kept, &left] {
        create!(Project {
            name: "Project",
            organization_id: Some(organization.id),
            user: &user,
        })
        .await?;
        create!(StoredFile {
            organization,
            user: &user,
            name: "file.txt",
            storage_key: format!("tenants/{}/file.txt", organization.id),
            size_bytes: 1,
        })
        .await?;
        create!(WebhookEndpoint {
            organization,
            user: &user,
            url: format!("https://example.com/{}/receive", organization.id),
            secret_encrypted: &laravel::crypt::encrypt_string("whsec_test")?,
            events: None,
        })
        .await?;
        create!(ApiKey {
            organization,
            user: &user,
            name: "Key",
            token_hash: format!("hash-{}", organization.id),
        })
        .await?;
        create!(AiConversation {
            organization,
            user: &user,
            title: "Conversation",
        })
        .await?;
        notify::notify_user(user.id, Some(organization.id), "Notice", "body").await?;
        audit::record(Some(user.id), Some(organization.id), "did", "project", None).await?;
    }
    create!(Project {
        name: "Personal",
        user: &user
    })
    .await?;
    notify::notify_user(user.id, None, "Personal notice", "body").await?;
    audit::record(Some(user.id), None, "did", "user", None).await?;

    let export = data_export::collect(&user).await?;

    assert_eq!(column(&export["memberships"], "role"), ["member"]);
    assert_eq!(column(&export["projects"], "name"), ["Project", "Personal"]);
    assert_eq!(column(&export["files"], "name"), ["file.txt"]);
    assert_eq!(
        column(&export["webhook_endpoints"], "url"),
        [format!("https://example.com/{}/receive", kept.id).as_str()]
    );
    assert_eq!(column(&export["api_keys"], "name"), ["Key"]);
    assert_eq!(column(&export["ai_conversations"], "title"), ["Conversation"]);
    assert_eq!(column(&export["notifications"], "title"), ["Notice", "Personal notice"]);
    assert_eq!(column(&export["audit_log"], "resource_type"), ["project", "user"]);

    Ok(())
}
