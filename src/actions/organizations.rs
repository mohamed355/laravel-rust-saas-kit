//! Organization teardown shared by the organization and account deletion
//! workflows (SPEC-013, SPEC-031).

use laravel::storage;

use crate::actions::billing;
use crate::models::{Organization, StoredFile, Subscription};
use crate::support::billing::SubscriptionStatus;

/// Cancels the organization's live subscriptions.
pub async fn cancel_subscriptions(organization_id: i64) -> laravel::Result<()> {
    let subscriptions = Subscription::query()
        .filter(Subscription::organization_id.eq(organization_id))
        .get()
        .await?;

    for subscription in subscriptions {
        if matches!(
            subscription.status.as_str(),
            "trialing" | "active" | "past_due" | "paused"
        ) {
            billing::transition(subscription, SubscriptionStatus::Canceled).await?;
        }
    }

    Ok(())
}

/// Deletes the organization together with the files it stored. Memberships,
/// projects, invitations and file rows cascade. Storage knows nothing of the
/// database, so the blobs go first: a blob that fails to delete leaves the
/// rows, and the next run finds every key again.
pub async fn erase(organization_id: i64) -> laravel::Result<()> {
    let Some(organization) = Organization::find(organization_id).await? else {
        return Ok(());
    };

    let keys: Vec<String> = StoredFile::query()
        .filter(StoredFile::organization_id.eq(organization_id))
        .get()
        .await?
        .into_iter()
        .map(|file| file.storage_key)
        .collect();

    for key in keys {
        storage::delete(&key).await?;
    }
    organization.delete().await?;

    Ok(())
}
