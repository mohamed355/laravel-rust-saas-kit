use laravel::db;
use laravel::model::create;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};
use laravel::{mail, workflow};

use app::config::privacy::Privacy;
use app::jobs::generate_data_export::GenerateDataExport;
use app::jobs::prune_privacy_records::PrunePrivacyRecords;
use app::models::{AuditLog, ConsentRecord, DataExport, User};

/// Application that keeps failed jobs for 90 days.
fn ninety_days() -> Application {
    app::testing::configure()
        .with_env("FAILED_JOBS_RETENTION_DAYS", "90")
        .create()
}

async fn audited(action: &str) -> laravel::Result<Option<AuditLog>> {
    AuditLog::first_where(AuditLog::action.eq(action)).await
}

async fn decision(user: Option<&User>, purpose: &str) -> laravel::Result<ConsentRecord> {
    create!(ConsentRecord {
        user_id: user.map(|user| user.id),
        purpose: purpose,
        granted: true,
        source: "cookie_banner",
        policy_version: "1.0",
        ip_hash: None,
        user_agent: None,
    })
    .await
}

async fn exports_of(user_id: i64) -> laravel::Result<u64> {
    DataExport::query()
        .filter(DataExport::user_id.eq(user_id))
        .count()
        .await
}

#[laravel::test(app = ninety_days)]
async fn failed_jobs_are_flushed_daily_after_the_configured_retention(app: Application) {
    // 90 days of retention, in the hours `queue:flush` takes.
    app.command("schedule:list -v")
        .await
        .assert_successful()
        .assert_output_contains("queue:flush '--hours' '2160'");
}

#[laravel::test]
async fn pruning_removes_old_visitor_decisions_and_keeps_the_users_own(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let user = User::factory().create().await?;
    let old_visitor = decision(None, "cookies.analytics").await?;
    let new_visitor = decision(None, "cookies.marketing").await?;
    let old_user = decision(Some(&user), "cookies.analytics").await?;

    let retention_days = laravel::config().section::<Privacy>().consent_record_retention_days;
    let too_old = laravel::now().minus((retention_days + 1).days()).timestamp();
    for record in [&old_visitor, &old_user] {
        let id = record.id;
        db::query!("UPDATE consent_records SET created_at = {too_old} WHERE id = {id}")
            .update()
            .await?;
    }

    app.job(PrunePrivacyRecords).await.assert_succeeded();

    assert!(ConsentRecord::find(old_visitor.id).await?.is_none());
    assert!(ConsentRecord::find(new_visitor.id).await?.is_some());
    assert!(ConsentRecord::find(old_user.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn an_operator_starts_an_export_by_e_mail_address(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;

    // The address matches whatever its case.
    app.command(&format!("privacy:export {}", user.email.to_uppercase()))
        .await
        .assert_successful()
        .assert_error_output_contains("queued for");

    let pushed = queue.pushed::<GenerateDataExport>();
    assert_eq!(pushed.len(), 1);
    let export = DataExport::find(pushed[0].job().export_id).await?.expect("export row");
    assert_eq!(export.user_id, user.id);

    let operator = audited("privacy.export_requested_by_operator").await?.expect("audited");
    assert_eq!(operator.user_id, None);
    assert_eq!(operator.resource_type, "user");
    assert_eq!(operator.resource_id, Some(user.id));

    // Once the worker has written the file, a second run says where it is
    // instead of queuing another export.
    app.job(GenerateDataExport { export_id: export.id })
        .await
        .assert_succeeded();

    let path = format!("privacy/exports/{}/{}.json", user.id, export.id);
    disk.assert_exists(&path).await;
    app.command(&format!("privacy:export {}", user.email))
        .await
        .assert_successful()
        .assert_output_contains(&format!("Export {} is ready: {path}", export.id));
    assert_eq!(exports_of(user.id).await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_operator_schedules_an_erasure_only_after_confirming(app: Application) -> laravel::Result<()> {
    let _ = workflow::fake();
    let _ = mail::fake();
    let user = User::factory().create().await?;
    let grace_days = laravel::config().section::<Privacy>().account_deletion_grace_days;
    let question = format!("Erase the account of {} in {grace_days} days?", user.email);

    app.command(&format!("privacy:erase {}", user.email))
        .expects_confirmation(&question, false)
        .await
        .assert_successful()
        .assert_output_contains("Cancelled");
    assert!(
        User::find(user.id)
            .await?
            .expect("user")
            .deletion_requested_at
            .is_none()
    );

    app.command(&format!("privacy:erase {}", user.email))
        .expects_confirmation(&question, true)
        .await
        .assert_successful()
        .assert_error_output_contains("is scheduled");

    assert!(
        User::find(user.id)
            .await?
            .expect("user")
            .deletion_requested_at
            .is_some()
    );
    let operator = audited("privacy.deletion_requested_by_operator")
        .await?
        .expect("audited");
    assert_eq!(operator.user_id, None);
    assert_eq!(operator.resource_type, "user");
    assert_eq!(operator.resource_id, Some(user.id));

    // The request is pending, so a second run changes nothing and asks nothing.
    app.command(&format!("privacy:erase {}", user.email))
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("already pending");

    Ok(())
}

#[laravel::test]
async fn the_operator_commands_refuse_an_address_no_user_has(app: Application) {
    app.command("privacy:export nobody@example.com")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("No user has the e-mail address nobody@example.com.");

    app.command("privacy:erase nobody@example.com")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("No user has the e-mail address nobody@example.com.");
}

#[cfg(feature = "pro")]
#[laravel::test]
async fn privacy_erase_refuses_while_the_user_owns_an_organization_with_members(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let organization = app::actions::tenancy::ensure_initial_organization(&owner).await?;
    let member = User::factory().create().await?;
    create!(app::models::OrganizationMembership {
        organization: &organization,
        user: &member,
        role: "member",
    })
    .await?;

    app.command(&format!("privacy:erase {}", owner.email))
        .await
        .assert_exit_code(1)
        .assert_error_output_contains(&format!(
            "still owns an organization with other members: {}",
            organization.name
        ));
    assert!(
        User::find(owner.id)
            .await?
            .expect("owner")
            .deletion_requested_at
            .is_none()
    );

    Ok(())
}
