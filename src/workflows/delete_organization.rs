use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::actions::organizations;
use crate::models::Organization;

/// Organization deletion (SPEC-013 Workflow 5): a grace period during
/// which the request can be withdrawn (deletion_requested_at cleared),
/// then subscriptions are canceled and the organization is deleted with
/// the files it stored (memberships, projects, invitations and file rows
/// cascade).
#[derive(Queueable)]
pub struct DeleteOrganization {
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
}

#[workflow]
impl DeleteOrganization {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.sleep(7.days()).await?;

        let still_requested = run
            .step("confirm deletion still requested", async {
                let organization = Organization::find(self.organization_id).await?;
                Ok::<bool, laravel::Error>(organization.is_some_and(|org| org.deletion_requested_at.is_some()))
            })
            .await?;

        if !still_requested {
            return Ok(());
        }

        run.step(
            "cancel subscriptions",
            organizations::cancel_subscriptions(self.organization_id),
        )
        .await?;
        run.step("delete organization", organizations::erase(self.organization_id))
            .await?;

        Ok(())
    }
}
