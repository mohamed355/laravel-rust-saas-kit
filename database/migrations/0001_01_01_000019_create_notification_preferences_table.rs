//! Migration: 01 01 000019 create notification preferences table. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("app_notifications", |table| {
            table.string("category").default("operational");
            table.string("dedupe_key").nullable();
        })
        .await?;

    tx.schema()
        .create("notification_preferences", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("category");
            table.boolean("in_app").default(true);
            table.boolean("mail").default(true);
            table.timestamps();
            table.unique(["user_id", "category"]);
        })
        .await?;

    tx.schema()
        .alter("app_notifications", |table| {
            table.unique(["user_id", "dedupe_key"]);
        })
        .await
}
