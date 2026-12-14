//! Mod module.

mod inspire;
mod privacy;

use laravel::config::Config;
use laravel::schedule::{self, Schedule};

use crate::config::privacy::Privacy;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule, config: &Config) {
    let privacy = config.section::<Privacy>();

    // A failed job keeps its payload, which may hold personal data.
    schedule
        .command("queue:flush --hours")
        .args([(privacy.failed_jobs_retention_days * 24).to_string()])
        .daily();
    schedule.call(prune_audit_logs).daily();
    schedule.call(prune_privacy_records).daily();
    #[cfg(feature = "pro")]
    {
        schedule.call(prune_expired_invitations).daily();
        schedule.call(prune_orphan_files).daily();
    }
}

async fn prune_audit_logs() -> laravel::Result<()> {
    crate::jobs::prune_audit_logs::PruneAuditLogs.dispatch().await?;

    Ok(())
}

async fn prune_privacy_records() -> laravel::Result<()> {
    crate::jobs::prune_privacy_records::PrunePrivacyRecords
        .dispatch()
        .await?;

    Ok(())
}

#[cfg(feature = "pro")]
async fn prune_orphan_files() -> laravel::Result<()> {
    crate::jobs::prune_orphan_files::PruneOrphanFiles.dispatch().await?;

    Ok(())
}

#[cfg(feature = "pro")]
async fn prune_expired_invitations() -> laravel::Result<()> {
    crate::jobs::prune_expired_invitations::PruneExpiredInvitations
        .dispatch()
        .await?;

    Ok(())
}
