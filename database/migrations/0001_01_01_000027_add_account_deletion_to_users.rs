//! Migration: 01 01 000027 add deletion requested at to users. Forward-only; never edit after release.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.timestamp("deletion_requested_at").nullable();
        })
        .await
}
