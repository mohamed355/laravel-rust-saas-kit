//! Account deletion (SPEC-031). Asking for deletion restricts the account
//! at once; after the grace period the workflow releases what other people
//! rely on and erases the user with everything that is only theirs.

use laravel::auth::RememberToken;
use laravel::db;
#[cfg(feature = "pro")]
use laravel::feature::HasFeatures;
use laravel::model::update;
use laravel::storage;
use laravel::time::Timestamp;

use crate::actions::audit;
use crate::config::privacy::Privacy;
use crate::mail::privacy::{DeletionCancelled, DeletionRequested};
use crate::models::{DataExport, User};
use crate::workflows::delete_account::DeleteAccount;
#[cfg(feature = "pro")]
use crate::{actions::organizations, models::ApiKey, models::Organization, models::OrganizationMembership};

/// Tables whose rows are the user's own and disappear with the account,
/// through a cascading foreign key or an explicit delete. `organizations`
/// covers the ones the user owned alone; the others are deleted first.
pub const ERASED_WITH_ACCOUNT: &[&str] = &[
    "legal_acceptances",
    "consent_records",
    "mfa_recovery_codes",
    "user_preferences",
    "notification_preferences",
    "app_notifications",
    "api_keys",
    "ai_conversations",
    "organization_memberships",
    "data_exports",
    "sessions",
    "organizations",
    "projects",
    "files",
    "webhook_endpoints",
];

/// Tables whose rows may outlive the account inside an organization that
/// stays: the organization's owner takes them over first.
pub const TRANSFERRED_TO_ORGANIZATION_OWNER: &[&str] = &["projects", "files", "webhook_endpoints"];

/// Tables that keep a row after erasure, each with the reason.
pub const RETAINED: &[(&str, &str)] = &[(
    "audit_logs",
    "append-only trail; the numeric id is kept so the trail stays complete",
)];

/// Organizations the user still owns together with other people. Erasure
/// waits until ownership is transferred.
#[cfg(feature = "pro")]
pub async fn blockers(user: &User) -> laravel::Result<Vec<String>> {
    let mut blocked = Vec::new();

    for organization in owned_organizations(user.id).await? {
        let has_members = OrganizationMembership::query()
            .filter(OrganizationMembership::organization_id.eq(organization.id))
            .filter(OrganizationMembership::user_id.ne(user.id))
            .first()
            .await?
            .is_some();
        if has_members {
            blocked.push(organization.name);
        }
    }

    Ok(blocked)
}

/// Organizations the user still owns together with other people. The
/// Community edition has no organizations, so nothing blocks erasure.
#[cfg(not(feature = "pro"))]
pub async fn blockers(_: &User) -> laravel::Result<Vec<String>> {
    Ok(Vec::new())
}

/// Whether the account still carries the request made at `requested_at`. The
/// stored mark is cut to microseconds and the request's instant is not, hence
/// `<=`; a request made later leaves a later mark and starts a run of its own.
fn pending(user: &User, requested_at: Timestamp) -> bool {
    user.deletion_requested_at.is_some_and(|at| at <= requested_at)
}

/// Whether the request a run serves is still pending.
pub async fn still_requested(user_id: i64, requested_at: Timestamp) -> laravel::Result<bool> {
    Ok(User::find(user_id)
        .await?
        .is_some_and(|user| pending(&user, requested_at)))
}

/// Marks the request, drops every credential, ends every session and
/// schedules the erasure.
pub async fn request(user: &User) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let user_id = user.id;

    // A query update rather than `update!` on the model: every column is
    // written, even when the in-memory user no longer matches the row.
    update!(User::query().filter(User::id.eq(user_id)) {
        deletion_requested_at: Some(now),
        api_token: None::<String>,
        remember_token: None::<RememberToken>,
        pending_email: None::<String>,
        email_change_token_hash: None::<String>,
        email_change_requested_at: None::<Timestamp>,
    })
    .await?;

    #[cfg(feature = "pro")]
    ApiKey::query().filter(ApiKey::user_id.eq(user_id)).delete().await?;
    erase_sessions(user_id).await?;

    let privacy = laravel::config().section::<Privacy>().clone();
    DeleteAccount {
        user_id,
        requested_at: now,
    }
    .start()
    .await?;

    audit::record(Some(user_id), None, "privacy.deletion_requested", "user", Some(user_id)).await?;

    laravel::mail::to(user)
        .queue(DeletionRequested {
            grace_days: privacy.account_deletion_grace_days,
            privacy_url: laravel::url::to("/profile/privacy"),
            locale: crate::http::handlers::profile::locale_for(user).await,
        })
        .await?;

    Ok(())
}

/// Withdraws a pending request and says whether there was one. The audit
/// entry and the mail belong to a request that really was withdrawn. The
/// scheduled erasure notices the cleared mark and stops by itself.
pub async fn cancel(user: &User) -> laravel::Result<bool> {
    let withdrawn = update!(User::query()
        .filter(User::id.eq(user.id))
        .filter(!User::deletion_requested_at.is_null()) {
        deletion_requested_at: None::<Timestamp>,
    })
    .await?;

    if withdrawn == 0 {
        return Ok(false);
    }

    audit::record(Some(user.id), None, "privacy.deletion_cancelled", "user", Some(user.id)).await?;

    laravel::mail::to(user)
        .queue(DeletionCancelled {
            privacy_url: laravel::url::to("/profile/privacy"),
            locale: crate::http::handlers::profile::locale_for(user).await,
        })
        .await?;

    Ok(true)
}

/// Deletes the user's session rows. With a server-side session store this
/// signs the user out everywhere at once.
pub async fn erase_sessions(user_id: i64) -> laravel::Result<()> {
    db::query!("DELETE FROM sessions WHERE user_id = {user_id}")
        .delete()
        .await?;

    Ok(())
}

/// Hands over or removes everything that other people rely on, for the
/// request made at `requested_at`. One withdrawn or replaced in the meantime
/// releases nothing, whenever this runs: a step that is tried again does not
/// run the confirmation again. A new blocker fails the step for good, and the
/// account stays restricted until the user withdraws the request and asks
/// again.
#[cfg(feature = "pro")]
pub async fn release_resources(user: &User, requested_at: Timestamp) -> laravel::Result<()> {
    if !pending(user, requested_at) {
        return Ok(());
    }

    let blockers = blockers(user).await?;
    if !blockers.is_empty() {
        return Err(laravel::workflow::fatal(laravel::Error::msg(format!(
            "you still own an organization with other members: {}",
            blockers.join(", ")
        ))));
    }

    for organization in owned_organizations(user.id).await? {
        organizations::cancel_subscriptions(organization.id).await?;
        organizations::erase(organization.id).await?;
    }

    transfer_to_organization_owners(user.id).await?;
    forget_email(&user.email).await?;

    Ok(())
}

/// Hands over or removes everything that other people rely on. The
/// Community edition keeps personal data only, all of it erased with the user.
#[cfg(not(feature = "pro"))]
pub async fn release_resources(_: &User, _: Timestamp) -> laravel::Result<()> {
    Ok(())
}

/// Erases the account of the request made at `requested_at`, unless it was
/// withdrawn or replaced in the meantime. Everything happens in one
/// transaction, so nothing an organization still needs can cascade away with
/// the user row.
pub async fn erase(user_id: i64, requested_at: Timestamp) -> laravel::Result<()> {
    let Some(user) = User::find(user_id).await? else {
        return Ok(());
    };
    if !pending(&user, requested_at) {
        return Ok(());
    }

    let export_paths: Vec<String> = DataExport::query()
        .filter(DataExport::user_id.eq(user_id))
        .get()
        .await?
        .into_iter()
        .filter_map(|export| export.path)
        .collect();

    #[cfg(feature = "pro")]
    forget_feature_flags(&user).await?;

    // The export files go before the rows that name them: if one cannot be
    // removed, its row stays and the next attempt finds the path again.
    for path in &export_paths {
        storage::delete(path).await?;
    }

    db::transaction_with_attempts(3, async move |_| {
        #[cfg(feature = "pro")]
        {
            guard_organizations(user_id).await?;
            transfer_to_organization_owners(user_id).await?;
        }
        erase_sessions(user_id).await?;
        user.delete().await?;
        Ok(())
    })
    .await?;

    audit::record(None, None, "privacy.account_erased", "user", Some(user_id)).await
}

/// Whether the organization disappears with the account of its owner, who
/// asked to be erased. From then on nobody joins it, so no member appears
/// between the check that frees the account and the erasure.
#[cfg(feature = "pro")]
pub async fn closes_with_owner(organization: &Organization) -> laravel::Result<bool> {
    Ok(User::find(organization.owner_id)
        .await?
        .is_some_and(|owner| owner.deletion_requested_at.is_some()))
}

/// Removes the rollout flags an operator stored for the user. The feature
/// store keys them by the user's id, not by a foreign key.
#[cfg(feature = "pro")]
async fn forget_feature_flags(user: &User) -> laravel::Result<()> {
    let names: Vec<String> = user.features().all().await?.keys().cloned().collect();

    for name in names {
        if let Some(flag) = user.features().find(&name).await? {
            user.features().forget(flag).await?;
        }
    }

    Ok(())
}

#[cfg(feature = "pro")]
async fn owned_organizations(user_id: i64) -> laravel::Result<Vec<Organization>> {
    Organization::query()
        .filter(Organization::owner_id.eq(user_id))
        .get()
        .await
}

/// Refuses to go on while the user still owns an organization: its cascading
/// foreign key would delete the organization and everyone's data with it.
#[cfg(feature = "pro")]
async fn guard_organizations(user_id: i64) -> laravel::Result<()> {
    if owned_organizations(user_id).await?.is_empty() {
        return Ok(());
    }

    Err(laravel::workflow::fatal(laravel::Error::msg(
        "the user still owns an organization",
    )))
}

/// Gives the user's projects, files and webhook endpoints in organizations
/// that stay to each organization's owner. Safe to repeat.
#[cfg(feature = "pro")]
async fn transfer_to_organization_owners(user_id: i64) -> laravel::Result<()> {
    let organization_ids = db::query!(
        "SELECT DISTINCT organization_id FROM projects WHERE user_id = {user_id} AND organization_id IS NOT NULL
         UNION SELECT DISTINCT organization_id FROM files WHERE user_id = {user_id}
         UNION SELECT DISTINCT organization_id FROM webhook_endpoints WHERE user_id = {user_id}"
    )
    .select()
    .await?;

    for row in organization_ids {
        let organization_id: i64 = row.try_get("organization_id")?;
        let Some(organization) = Organization::find(organization_id).await? else {
            continue;
        };
        let owner_id = organization.owner_id;

        db::query!(
            "UPDATE projects SET user_id = {owner_id} WHERE organization_id = {organization_id} AND user_id = {user_id}"
        )
        .update()
        .await?;
        db::query!(
            "UPDATE files SET user_id = {owner_id} WHERE organization_id = {organization_id} AND user_id = {user_id}"
        )
        .update()
        .await?;
        db::query!("UPDATE webhook_endpoints SET user_id = {owner_id} WHERE organization_id = {organization_id} AND user_id = {user_id}")
            .update()
            .await?;
    }

    Ok(())
}

/// Removes the traces an erased address leaves in other people's data:
/// invitations sent to it and its text inside in-app notifications.
#[cfg(feature = "pro")]
async fn forget_email(email: &str) -> laravel::Result<()> {
    let placeholder = "[e-mail removed]";
    let pattern = format!("%{email}%");

    db::query!("DELETE FROM organization_invitations WHERE email = {email}")
        .delete()
        .await?;
    db::query!(
        "UPDATE app_notifications SET body = REPLACE(body, {email}, {placeholder}), updated_at = CURRENT_TIMESTAMP WHERE body LIKE {pattern}"
    )
    .update()
    .await?;

    Ok(())
}
