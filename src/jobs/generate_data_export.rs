use laravel::model::update;
use laravel::queue::{Queueable, job};
use laravel::storage;

use crate::actions::{audit, data_export};
use crate::mail::privacy::ExportReady;
use crate::models::{DataExport, User};

/// Writes a requested data export to the private disk and tells the owner
/// (SPEC-031). Safe to retry: the file path comes from the export id, so a
/// second attempt overwrites the first file instead of leaving one behind.
#[derive(Queueable)]
pub struct GenerateDataExport {
    /// Export to generate.
    pub export_id: i64,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl GenerateDataExport {
    /// Handle.
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut export) = DataExport::find(self.export_id).await? else {
            return Ok(());
        };
        let Some(user) = User::find(export.user_id).await? else {
            return Ok(());
        };

        let data = data_export::collect(&user).await?;
        let path = format!("privacy/exports/{}/{}.json", user.id, export.id);
        storage::put(&path, serde_json::to_vec_pretty(&data)?).await?;
        update!(export { path: Some(path) }).await?;

        audit::record(
            Some(user.id),
            None,
            "privacy.export_ready",
            "data_export",
            Some(export.id),
        )
        .await?;

        laravel::mail::to(&user)
            .queue(ExportReady {
                privacy_url: laravel::url::to("/profile/privacy"),
                locale: crate::http::handlers::profile::locale_for(&user).await,
            })
            .await?;

        Ok(())
    }
}
