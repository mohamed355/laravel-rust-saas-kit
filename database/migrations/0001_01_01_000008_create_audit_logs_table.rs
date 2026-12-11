//! Migration: 01 01 000008 create audit logs table. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table.big_integer("organization_id").nullable().index();
            table.big_integer("user_id").nullable().index();
            table.string("action");
            table.string("resource_type");
            table.big_integer("resource_id").nullable();
            table.timestamps();
        })
        .await
}
