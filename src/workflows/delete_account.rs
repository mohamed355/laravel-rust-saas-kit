use laravel::queue::Queueable;
use laravel::time::{Timestamp, ToSpan};
use laravel::workflow::{Run, workflow};

use crate::actions::account_deletion;
use crate::config::privacy::Privacy;
use crate::mail::privacy::DeletionBlocked;
use crate::models::User;

/// Account erasure (SPEC-031): the grace period from
/// `ACCOUNT_DELETION_GRACE_DAYS`, during which the request can be withdrawn,
/// then shared resources are released and the user row is deleted with
/// everything that is only theirs.
#[derive(Queueable)]
pub struct DeleteAccount {
    /// User this record belongs to.
    pub user_id: i64,
    /// `deletion_requested_at` of the request this run serves. A request
    /// made later starts its own run and leaves this one to stop here.
    pub requested_at: Timestamp,
}

#[workflow]
impl DeleteAccount {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        let privacy = laravel::config().section::<Privacy>().clone();
        run.sleep(privacy.account_deletion_grace_days.days()).await?;

        // Not `==`: the stored mark is cut to microseconds, the request's
        // instant is not, and an older run must not erase a newer request.
        let still_requested = run
            .step("confirm deletion still requested", async {
                let user = User::find(self.user_id).await?;
                Ok::<bool, laravel::Error>(
                    user.is_some_and(|user| user.deletion_requested_at.is_some_and(|at| at <= self.requested_at)),
                )
            })
            .await?;

        if !still_requested {
            return Ok(());
        }

        run.step("release shared resources", async {
            let user = User::find_or_fail(self.user_id).await?;
            account_deletion::release_resources(&user).await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

        run.step("erase account", async {
            account_deletion::erase(self.user_id).await?;
            Ok::<(), laravel::Error>(())
        })
        .await?;

        Ok(())
    }

    /// Tells the user why the erasure stopped, so the account is not left
    /// restricted without an explanation.
    async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        let Some(user) = User::find(self.user_id).await? else {
            return Ok(());
        };

        laravel::mail::to(&user)
            .send(DeletionBlocked {
                reason: error.to_string(),
                privacy_url: laravel::url::to("/profile/privacy"),
                locale: crate::http::handlers::profile::locale_for(&user).await,
            })
            .await?;

        Ok(())
    }
}
