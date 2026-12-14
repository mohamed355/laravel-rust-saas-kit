//! Migration: 01 01 000004 add api token to users. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("api_token").nullable().index();
        })
        .await
}
