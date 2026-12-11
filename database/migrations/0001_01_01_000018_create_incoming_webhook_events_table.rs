//! Migration: 01 01 000018 create incoming webhook events table. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("incoming_webhook_events", |table| {
            table.id();
            table.string("provider").index();
            table.string("event_id").unique();
            table.string("event_type").index();
            table.text("payload");
            table.timestamp("processed_at").nullable();
            table.timestamps();
        })
        .await
}
