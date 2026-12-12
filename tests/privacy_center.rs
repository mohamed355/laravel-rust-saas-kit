use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::workflow::Status;
use laravel::{db, mail, workflow};

use app::actions::account_deletion;
use app::config::privacy::Privacy;
use app::http::handlers::mfa::MFA_VERIFIED_KEY;
use app::jobs::prune_privacy_records::PrunePrivacyRecords;
use app::mail::privacy::{DeletionCancelled, DeletionRequested, EmailChangeRequested, ExportReady};
use app::models::{AuditLog, DataExport, Project, User};
use app::workflows::delete_account::DeleteAccount;

fn verified() -> serde_json::Value {
    serde_json::json!({ MFA_VERIFIED_KEY: true })
}

async fn grace_days() -> i64 {
    laravel::config().section::<Privacy>().account_deletion_grace_days
}

async fn add_session(user_id: i64) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    db::query!(
        "INSERT INTO sessions (id, user_id, payload, last_activity) VALUES ('test-session', {user_id}, '', {now})"
    )
    .insert()
    .await?;

    Ok(())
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
async fn users_can_export_their_data_and_download_it_as_json(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let mail = mail::fake();
    let user = User::factory().create().await?;
    Project::factory().for_(Project::user, &user).create().await?;

    app.post("/profile/privacy/exports")
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_redirect_back_without_errors();

    let export = DataExport::first_where(DataExport::user_id.eq(user.id))
        .await?
        .expect("export requested");
    let export_id = export.id;
    mail.assert_queued_where::<ExportReady>(|queued| queued.has_to(user.email.as_str()));

    let response = app
        .get(format!("/profile/privacy/exports/{}", export.id))
        .acting_as(&user)
        .with_session(verified())
        .await;
    response.assert_ok().assert_download("export.json");

    let body = response.text();
    let data: serde_json::Value = serde_json::from_str(&body)?;
    for set in [
        "account",
        "legal_acceptances",
        "consents",
        "preferences",
        "projects",
        "sessions",
        "audit_log",
        "data_exports",
    ] {
        assert!(data.get(set).is_some(), "the export has no `{set}` set");
    }
    assert_eq!(data["account"]["email"], user.email);
    assert_eq!(data["projects"].as_array().expect("projects list").len(), 1);
    for secret in [
        "password",
        "mfa_secret",
        "mfa_last_step",
        "storage_key",
        "token_hash",
        "api_token",
    ] {
        assert!(!body.contains(secret), "the export leaks `{secret}`");
    }

    // Every step of the export's life reaches the audit trail.
    for action in [
        "privacy.export_requested",
        "privacy.export_ready",
        "privacy.export_downloaded",
    ] {
        assert!(
            AuditLog::first_where(AuditLog::action.eq(action)).await?.is_some(),
            "`{action}` was not audited"
        );
    }

    app.get("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_ok()
        .assert_inertia()
        .component("Privacy/Index")
        .satisfies("export", |export: serde_json::Value| {
            export["ready"] == true && export["id"].as_i64() == Some(export_id)
        });

    Ok(())
}

#[laravel::test]
async fn exports_are_only_reachable_by_their_owner(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let export = create!(DataExport {
        user: &owner,
        path: Some("privacy/exports/1/1.json".to_string()),
        expires_at: laravel::now().plus(1.days()).timestamp(),
    })
    .await?;
    storage::put("privacy/exports/1/1.json", "{}").await?;
    let path = format!("/profile/privacy/exports/{}", export.id);

    app.get(&path)
        .acting_as(&intruder)
        .with_session(verified())
        .await
        .assert_not_found();
    app.delete(&path)
        .from("/profile/privacy")
        .acting_as(&intruder)
        .with_session(verified())
        .await
        .assert_not_found();
    assert!(
        DataExport::find(export.id).await?.is_some(),
        "a foreign delete removed it"
    );

    app.get(&path)
        .acting_as(&owner)
        .with_session(verified())
        .await
        .assert_ok()
        .assert_download("export.json");

    app.delete(&path)
        .from("/profile/privacy")
        .acting_as(&owner)
        .with_session(verified())
        .await
        .assert_redirect_back_without_errors();
    assert!(DataExport::find(export.id).await?.is_none());
    _disk.assert_missing("privacy/exports/1/1.json").await;

    Ok(())
}

#[laravel::test]
async fn only_one_export_exists_at_a_time(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(DataExport {
        user: &user,
        path: None::<String>,
        expires_at: laravel::now().plus(1.days()).timestamp(),
    })
    .await?;

    app.post("/profile/privacy/exports")
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_redirect_back_with_errors(&["export"]);

    app.assert_database_count("data_exports", 1).await;

    Ok(())
}

#[laravel::test]
async fn expired_exports_are_pruned_with_their_files(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let expired = create!(DataExport {
        user: &user,
        path: Some("privacy/exports/1/1.json".to_string()),
        expires_at: (laravel::now() - 1.days()).timestamp(),
    })
    .await?;
    let live = create!(DataExport {
        user: &user,
        path: None::<String>,
        expires_at: (laravel::now() + 1.days()).timestamp(),
    })
    .await?;
    storage::put("privacy/exports/1/1.json", "{}").await?;

    PrunePrivacyRecords.handle().await?;

    assert!(DataExport::find(expired.id).await?.is_none());
    assert!(DataExport::find(live.id).await?.is_some());
    _disk.assert_missing("privacy/exports/1/1.json").await;

    Ok(())
}

#[laravel::test]
async fn an_expired_export_does_not_hide_the_request_form_until_it_is_pruned(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _mail = mail::fake();
    let user = User::factory().create().await?;
    let expired = create!(DataExport {
        user: &user,
        path: Some("privacy/exports/1/1.json".to_string()),
        expires_at: (laravel::now() - 1.days()).timestamp(),
    })
    .await?;

    app.get("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_ok()
        .assert_inertia()
        .component("Privacy/Index")
        .equals("export", json!(null));

    // A new one can be asked for right away; the daily prune still owns the old row.
    app.post("/profile/privacy/exports")
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_redirect_back_without_errors();
    assert!(DataExport::find(expired.id).await?.is_some());
    app.assert_database_count("data_exports", 2).await;

    Ok(())
}

#[laravel::test]
async fn an_export_file_that_cannot_be_removed_keeps_the_account_until_a_retry(
    app: Application,
) -> laravel::Result<()> {
    let _ = &app;
    let _disk = storage::fake("local")?;
    let _workflows = workflow::fake();
    let _mail = mail::fake();
    let user = User::factory().create().await?;
    let user_id = user.id;
    // A directory stands where the export file is, so the disk cannot remove it as a file.
    let path = format!("privacy/exports/{user_id}/9.json");
    storage::put(&format!("{path}/keep"), "{}").await?;
    let export = create!(DataExport {
        user: &user,
        path: Some(path.clone()),
        expires_at: laravel::now().plus(7.days()).timestamp(),
    })
    .await?;

    account_deletion::request(&user).await?;
    let requested_at = User::find_or_fail(user_id)
        .await?
        .deletion_requested_at
        .expect("requested");

    assert!(account_deletion::erase(user_id, requested_at).await.is_err());
    assert!(
        User::find(user_id).await?.is_some(),
        "the account left before its export file"
    );
    assert!(
        DataExport::find(export.id).await?.is_some(),
        "nothing names the file any more"
    );

    storage::delete_directory(&path).await?;
    account_deletion::erase(user_id, requested_at).await?;
    assert!(User::find(user_id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn a_deletion_request_needs_the_current_password_and_a_typed_confirmation(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/profile/privacy/account")
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .form([("current_password", "password"), ("confirmation", "delete")])
        .await
        .assert_redirect_back_with_errors(&["confirmation"]);

    app.post("/profile/privacy/account")
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .form([("current_password", "wrong-current"), ("confirmation", "DELETE")])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    assert!(User::find_or_fail(user.id).await?.deletion_requested_at.is_none());

    Ok(())
}

#[laravel::test]
async fn a_deletion_request_restricts_the_account_until_it_is_withdrawn(app: Application) -> laravel::Result<()> {
    let _workflows = workflow::fake();
    let mail = mail::fake();
    let user = create!(User::factory() { password: "password" }).await?;
    let user_id = user.id;
    add_session(user_id).await?;
    laravel::db::query!("UPDATE users SET api_token = 'tok_stale' WHERE id = {user_id}")
        .update()
        .await?;

    app.post("/profile/privacy/account")
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .form([("current_password", "password"), ("confirmation", "DELETE")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("Your account will be erased");

    let pending = User::find_or_fail(user_id).await?;
    assert!(pending.deletion_requested_at.is_some());
    assert!(pending.api_token.is_none());
    app.assert_database_missing("sessions", json!({ "user_id": user_id }))
        .await;
    _workflows.assert_started_where::<DeleteAccount>(|run| run.user_id == user_id);
    mail.assert_queued_where::<DeletionRequested>(|queued| queued.has_to(pending.email.as_str()));

    for path in ["/dashboard", "/projects", "/profile"] {
        app.get(path)
            .acting_as(&pending)
            .with_session(verified())
            .await
            .assert_redirect_to("/profile/privacy");
    }

    app.get("/profile/privacy")
        .acting_as(&pending)
        .with_session(verified())
        .await
        .assert_ok()
        .assert_inertia()
        .component("Privacy/Index")
        .satisfies("deletion_requested_at", |at: String| !at.is_empty())
        .equals("grace_days", grace_days().await);

    app.delete("/profile/privacy/account")
        .from("/profile/privacy")
        .acting_as(&pending)
        .with_session(verified())
        .await
        .assert_redirect_back_without_errors()
        .assert_session_has("status", "Your deletion request was withdrawn.");

    let restored = User::find_or_fail(user_id).await?;
    assert!(restored.deletion_requested_at.is_none());
    app.get("/dashboard")
        .acting_as(&restored)
        .with_session(verified())
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn withdrawing_without_a_pending_request_changes_nothing(app: Application) -> laravel::Result<()> {
    let _workflows = workflow::fake();
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.delete("/profile/privacy/account")
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_redirect_back_without_errors()
        .assert_session_missing("status");

    assert!(User::find_or_fail(user.id).await?.deletion_requested_at.is_none());
    assert!(mail.queued::<DeletionCancelled>().is_empty());
    assert!(
        AuditLog::first_where(AuditLog::action.eq("privacy.deletion_cancelled"))
            .await?
            .is_none(),
        "a request that did not exist was audited as cancelled"
    );

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/profile/privacy").await.assert_redirect_to("/login");
    app.get("/profile/privacy/exports/1").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_account_is_erased_with_its_own_data_after_the_grace_period(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _workflows = workflow::fake();
    let _mail = mail::fake();
    let user = User::factory().create().await?;
    let user_id = user.id;
    Project::factory().for_(Project::user, &user).create().await?;
    let export = create!(DataExport {
        user: &user,
        path: Some(format!("privacy/exports/{user_id}/9.json")),
        expires_at: laravel::now().plus(7.days()).timestamp(),
    })
    .await?;
    storage::put(export.path.as_deref().expect("path"), "{}").await?;
    add_session(user_id).await?;

    account_deletion::request(&user).await?;
    let mark = User::find_or_fail(user_id)
        .await?
        .deletion_requested_at
        .expect("requested");
    // The run keeps the request's nanoseconds; the stored mark is cut to microseconds.
    let requested_at = mark.plus(500.nanoseconds());

    assert_eq!(
        erasure_after_grace(&app, user_id, requested_at).await,
        Status::Completed
    );

    assert!(User::find(user_id).await?.is_none());
    app.assert_database_count("projects", 0).await;
    app.assert_database_count("data_exports", 0).await;
    app.assert_database_missing("sessions", json!({ "user_id": user_id }))
        .await;
    disk.assert_missing(&format!("privacy/exports/{user_id}/9.json")).await;

    let erased = AuditLog::first_where(AuditLog::action.eq("privacy.account_erased"))
        .await?
        .expect("erasure audited");
    assert_eq!(erased.resource_id, Some(user_id));
    assert!(erased.user_id.is_none());

    Ok(())
}

#[laravel::test]
async fn a_run_leaves_a_withdrawn_or_replaced_request_alone(app: Application) -> laravel::Result<()> {
    let _workflows = workflow::fake();
    let _mail = mail::fake();
    let user = User::factory().create().await?;
    let user_id = user.id;

    account_deletion::request(&user).await?;
    let first = User::find_or_fail(user_id)
        .await?
        .deletion_requested_at
        .expect("requested");

    account_deletion::cancel(&user).await?;
    assert_eq!(erasure_after_grace(&app, user_id, first).await, Status::Completed);
    assert!(User::find(user_id).await?.is_some(), "a withdrawn request was erased");

    account_deletion::request(&user).await?;
    let second = User::find_or_fail(user_id)
        .await?
        .deletion_requested_at
        .expect("requested again");
    assert!(second > first);

    assert_eq!(erasure_after_grace(&app, user_id, first).await, Status::Completed);
    let pending = User::find_or_fail(user_id).await?;
    assert_eq!(pending.deletion_requested_at, Some(second));

    Ok(())
}

#[laravel::test]
async fn a_retry_after_the_confirmation_still_leaves_a_withdrawn_request_alone(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _workflows = workflow::fake();
    let _mail = mail::fake();
    let user = User::factory().create().await?;
    let user_id = user.id;
    // A directory stands where the export file is, so the last step fails and waits to be tried again.
    let path = format!("privacy/exports/{user_id}/9.json");
    storage::put(&format!("{path}/keep"), "{}").await?;
    let export = create!(DataExport {
        user: &user,
        path: Some(path.clone()),
        expires_at: laravel::now().plus(7.days()).timestamp(),
    })
    .await?;

    account_deletion::request(&user).await?;
    let requested_at = User::find_or_fail(user_id)
        .await?
        .deletion_requested_at
        .expect("requested");

    let run = app.workflow(DeleteAccount { user_id, requested_at }).await;
    app.travel(grace_days().await.days());
    run.advance().await;
    run.assert_step_ran("confirm deletion still requested");
    run.assert_retrying("erase account");

    // As the blocked notice tells them to, the user withdraws the request.
    account_deletion::cancel(&user).await?;
    storage::delete_directory(&path).await?;
    // The worker tries the step again once its backoff has passed.
    app.travel(10.seconds());
    run.advance().await;

    run.assert_completed();
    let kept = User::find(user_id)
        .await?
        .expect("a withdrawn request was erased when the step was tried again");
    assert!(kept.deletion_requested_at.is_none());
    assert!(
        DataExport::find(export.id).await?.is_some(),
        "the erasure ran for a withdrawn request"
    );
    assert!(
        AuditLog::first_where(AuditLog::action.eq("privacy.account_erased"))
            .await?
            .is_none(),
        "a withdrawn request was audited as erased"
    );

    Ok(())
}

#[laravel::test]
async fn changing_the_e_mail_needs_the_current_password_and_a_free_address(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let other = User::factory().create().await?;

    app.post("/profile/privacy/email")
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .form([("email", "new@example.com"), ("current_password", "wrong-current")])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    for email in [user.email.as_str(), other.email.as_str()] {
        app.post("/profile/privacy/email")
            .from("/profile/privacy")
            .acting_as(&user)
            .with_session(verified())
            .form([("email", email), ("current_password", "password")])
            .await
            .assert_redirect_back_with_errors(&["email"]);
    }
    assert!(User::find_or_fail(user.id).await?.pending_email.is_none());

    Ok(())
}

#[laravel::test]
async fn a_new_e_mail_address_is_stored_in_lower_case_so_its_user_can_still_sign_in(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/profile/privacy/email")
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .form([("email", "New@Example.com"), ("current_password", "password")])
        .await
        .assert_redirect_back_without_errors();

    // The confirmation mail goes to the address in lower case.
    assert!(mail.queued::<EmailChangeRequested>()[0].has_to("new@example.com"));
    let link = mail.queued::<EmailChangeRequested>()[0].mailable().confirm_url.clone();
    app.get(format!(
        "/email/confirm/{}",
        link.split_once("/email/confirm/").expect("link").1
    ))
    .await
    .assert_ok();
    assert_eq!(User::find_or_fail(user.id).await?.email, "new@example.com");

    // The sign-in form lower-cases what is typed, so the address still matches.
    app.post("/login")
        .form([("email", "New@Example.com"), ("password", "password")])
        .await
        .assert_redirect_to("/mfa/setup");

    Ok(())
}

#[laravel::test]
async fn a_confirmation_link_moves_the_pending_address_to_the_account(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { password: "password" }).await?;
    let user_id = user.id;

    app.post("/profile/privacy/email")
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .form([("email", "new@example.com"), ("current_password", "password")])
        .await
        .assert_redirect_back_without_errors();

    let queued = mail.queued::<EmailChangeRequested>();
    let link = queued[0].mailable().confirm_url.clone();
    assert!(queued[0].has_to("new@example.com") && link.contains("/email/confirm/"));
    let path = format!("/email/confirm/{}", link.split_once("/email/confirm/").expect("link").1);

    app.get(&path)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Privacy/EmailConfirmed")
        .equals("email", "new@example.com");
    let changed = User::find_or_fail(user_id).await?;
    assert_eq!(changed.email, "new@example.com");
    assert!(changed.email_verified_at.is_some());
    assert!(changed.pending_email.is_none() && changed.email_change_token_hash.is_none());

    // A spent link does nothing, and neither does one that is too old.
    app.get(&path)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Privacy/EmailConfirmed")
        .equals("email", json!(null));

    app.post("/profile/privacy/email")
        .from("/profile/privacy")
        .acting_as(&changed)
        .with_session(verified())
        .form([("email", "later@example.com"), ("current_password", "password")])
        .await
        .assert_redirect_back_without_errors();
    let stale = mail.queued::<EmailChangeRequested>()[1].mailable().confirm_url.clone();
    let stale = format!(
        "/email/confirm/{}",
        stale.split_once("/email/confirm/").expect("link").1
    );
    db::query!("UPDATE users SET email_change_requested_at = NOW() - INTERVAL '61 minutes' WHERE id = {user_id}")
        .update()
        .await?;

    app.get(&stale)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Privacy/EmailConfirmed")
        .equals("email", json!(null));
    let unchanged = User::find_or_fail(user_id).await?;
    assert_eq!(unchanged.email, "new@example.com");

    Ok(())
}
