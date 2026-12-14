//! Migration: 01 01 000017 create app notifications table. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("app_notifications", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("organization_id").nullable().index();
            table.string("title");
            table.text("body").nullable();
            table.timestamp("read_at").nullable();
            table.timestamps();
            table.index(["user_id", "read_at"]);
        })
        .await
}
