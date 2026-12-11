//! Migration: 01 01 000012 add platform admin to users. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("is_platform_admin").default(false);
        })
        .await
}
