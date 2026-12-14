//! Migration: 01 01 000030 replace the queue index on the jobs table. Forward-only; never edit after release.

use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Laravel Rust 0.3.0 creates the composite index on fresh installs. A database migrated before
    // the upgrade keeps the single-column one, because an applied migration never runs again.
    db::query!(tx, "CREATE INDEX IF NOT EXISTS jobs_queue_id_index ON jobs (queue, id)")
        .statement()
        .await?;
    db::query!(tx, "DROP INDEX IF EXISTS jobs_queue_index").statement().await?;

    Ok(())
}
