use laravel::queue::{Queueable, job};
use laravel::storage;
use laravel::time::{Dates, ToSpan};

use crate::config::privacy::Privacy;
use crate::models::{ConsentRecord, DataExport};

/// Removes what has passed its retention window (SPEC-031): data exports
/// together with the stored file, and the consent decisions of visitors.
/// A user's decisions stay until the account is erased. Idempotent: a second
/// run finds nothing.
#[derive(Queueable)]
pub struct PrunePrivacyRecords;

#[job]
impl PrunePrivacyRecords {
    /// Handle.
    pub async fn handle(self) -> laravel::Result<()> {
        let retention_days = laravel::config().section::<Privacy>().consent_record_retention_days;
        let now = laravel::now();

        let expired = DataExport::query()
            .filter(DataExport::expires_at.lt(now.timestamp()))
            .get()
            .await?;

        for export in expired {
            if let Some(path) = &export.path {
                storage::delete(path).await?;
            }
            export.delete().await?;
        }

        ConsentRecord::query()
            .filter(ConsentRecord::user_id.is_null())
            .filter(ConsentRecord::created_at.lt(now.minus(retention_days.days()).timestamp()))
            .delete()
            .await?;

        Ok(())
    }
}
