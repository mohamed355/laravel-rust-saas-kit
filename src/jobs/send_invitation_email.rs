use laravel::queue::{Queueable, job};
use laravel::time::Dates;

use crate::mail::member_invited::MemberInvited;
use crate::models::{Organization, OrganizationInvitation};

/// Delivers an organization invitation by e-mail (SPEC-011/012). The payload
/// carries the invitation's id and the accept link; the invitee's e-mail
/// address is read from the invitation when the job runs (SPEC-031), so a
/// failed job kept for inspection does not hold it. The link carries the
/// plain token transiently; at rest the invitation stores only the token's
/// SHA-256 hash. Retries with backoff; permanently failed jobs land in
/// failed_jobs for admin inspection.
#[derive(Queueable)]
pub struct SendInvitationEmail {
    /// Invitation to deliver.
    pub invitation_id: i64,
    /// Accept url.
    pub accept_url: String,
    /// Locale.
    pub locale: String,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()], timeout = 30.seconds())]
impl SendInvitationEmail {
    /// Handle.
    pub async fn handle(self) -> laravel::Result<()> {
        // The invitation may be gone, accepted or expired while the job
        // waited: its link would not work any more.
        let Some(invitation) = OrganizationInvitation::find(self.invitation_id).await? else {
            return Ok(());
        };
        if invitation.accepted_at.is_some() || invitation.expires_at.is_past() {
            return Ok(());
        }
        let Some(organization) = Organization::find(invitation.organization_id).await? else {
            return Ok(());
        };

        laravel::mail::to(&invitation.email)
            .send(MemberInvited {
                organization_name: organization.name,
                accept_url: self.accept_url,
                role: invitation.role,
                locale: self.locale,
            })
            .await?;

        Ok(())
    }
}
