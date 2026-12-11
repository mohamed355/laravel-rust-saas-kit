//! Migration: 01 01 000014 add deletion requested at to organizations. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("organizations", |table| {
            table.timestamp("deletion_requested_at").nullable();
        })
        .await
}
