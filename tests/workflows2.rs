#![cfg(feature = "pro")]
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use app::actions::{billing, tenancy};
use app::models::{Organization, StoredFile, Subscription, User};
use app::workflows::delete_organization::DeleteOrganization;
use app::workflows::export_organization_data::ExportOrganizationData;
use app::workflows::trial_lifecycle::TrialLifecycle;

#[laravel::test]
async fn trial_converts_to_active_after_the_window(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    let subscription = billing::subscribe(&organization, "professional", "fake").await?;

    let run = app
        .workflow(TrialLifecycle {
            subscription_id: subscription.id,
        })
        .await;
    run.assert_sleeping();

    app.travel(14.days());
    run.advance().await;
    run.assert_completed();

    let reloaded = Subscription::find_or_fail(subscription.id).await?;
    assert_eq!(reloaded.status, "active");

    Ok(())
}

#[laravel::test]
async fn trial_canceled_during_the_window_stays_canceled(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    let subscription = billing::subscribe(&organization, "starter", "fake").await?;
    billing::transition(
        subscription.clone(),
        app::support::billing::SubscriptionStatus::Canceled,
    )
    .await?;

    let run = app
        .workflow(TrialLifecycle {
            subscription_id: subscription.id,
        })
        .await;

    app.travel(14.days());
    run.advance().await;
    run.assert_completed();

    let reloaded = Subscription::find_or_fail(subscription.id).await?;
    assert_eq!(reloaded.status, "canceled");

    Ok(())
}

#[laravel::test]
async fn export_produces_a_private_tenant_file(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    let run = app
        .workflow(ExportOrganizationData {
            organization_id: organization.id,
            user_id: owner.id,
        })
        .await;
    run.assert_completed();

    let files = StoredFile::query()
        .filter(StoredFile::organization_id.eq(organization.id))
        .get()
        .await?;
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].name, "data-export.json");

    Ok(())
}

#[laravel::test]
async fn deletion_waits_the_grace_period_then_deletes(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let organization = create!(Organization {
        name: "Doomed Co",
        slug: "doomed-co",
        owner: &owner,
        deletion_requested_at: Some(laravel::now().timestamp()),
    })
    .await?;
    create!(StoredFile {
        organization: &organization,
        user: &owner,
        name: "doomed.txt",
        storage_key: "tenants/doomed/doomed.txt",
        size_bytes: 6,
    })
    .await?;
    storage::put("tenants/doomed/doomed.txt", "doomed").await?;

    let run = app
        .workflow(DeleteOrganization {
            organization_id: organization.id,
        })
        .await;
    run.assert_sleeping();
    assert!(Organization::find(organization.id).await?.is_some());
    disk.assert_exists("tenants/doomed/doomed.txt").await;

    app.travel(7.days());
    run.advance().await;
    run.assert_completed();

    assert!(Organization::find(organization.id).await?.is_none());
    // The stored files go with the organization, the blobs included.
    disk.assert_missing("tenants/doomed/doomed.txt").await;

    Ok(())
}
