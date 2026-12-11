//! Migration: 01 01 000021 create user preferences table. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_preferences", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("locale").default("en-US");
            table.string("timezone").default("UTC");
            table.timestamps();
            table.unique(["user_id"]);
        })
        .await
}
