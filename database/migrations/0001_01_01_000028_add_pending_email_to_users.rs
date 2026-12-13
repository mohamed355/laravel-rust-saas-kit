//! Migration: 01 01 000028 add pending email to users. Forward-only; never edit after release.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("pending_email").nullable();
            table.string("email_change_token_hash").nullable();
            table.timestamp("email_change_requested_at").nullable();
        })
        .await
}
