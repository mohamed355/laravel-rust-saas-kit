use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::validation::invalid;

use crate::actions::{audit, data_export};
use crate::http::handlers::profile;
use crate::models::{DataExport, User};
use crate::support::i18n;

/// Store.
pub async fn store(user: Authenticated<User>) -> laravel::Result<Redirect> {
    if data_export::live(user.id).await?.is_some() {
        invalid!(export => "You already have an export. Download it or delete it before asking for another.");
    }

    let export = data_export::start(&user).await?;
    audit::record(
        Some(user.id),
        None,
        "privacy.export_requested",
        "data_export",
        Some(export.id),
    )
    .await?;

    let locale = profile::locale_for(&user).await;
    Ok(Redirect::back().with("status", i18n::export_requested_notice(&locale)))
}

/// Show.
pub async fn show(user: Authenticated<User>, export: DataExport) -> laravel::Result<FileResponse> {
    owned(&user, &export)?;
    if !export.is_downloadable() {
        laravel::abort!(404);
    }

    audit::record(
        Some(user.id),
        None,
        "privacy.export_downloaded",
        "data_export",
        Some(export.id),
    )
    .await?;

    Ok(storage::download(export.path.as_deref().unwrap_or_default())?.name("export.json"))
}

/// Destroy.
pub async fn destroy(user: Authenticated<User>, export: DataExport) -> laravel::Result<Redirect> {
    owned(&user, &export)?;
    if let Some(path) = &export.path {
        storage::delete(path).await?;
    }
    export.delete().await?;

    audit::record(Some(user.id), None, "privacy.export_deleted", "data_export", None).await?;

    let locale = profile::locale_for(&user).await;
    Ok(Redirect::back().with("status", i18n::export_deleted_notice(&locale)))
}

/// An export exists for its owner only: anyone else gets a 404.
fn owned(user: &User, export: &DataExport) -> laravel::Result<()> {
    if export.user_id != user.id {
        laravel::abort!(404);
    }

    Ok(())
}
