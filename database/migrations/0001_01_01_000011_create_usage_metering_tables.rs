//! Migration: 01 01 000011 create usage metering tables. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("usage_records", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .cascade_on_delete();
            table.string("metric").index();
            table.big_integer("amount").default(1);
            table.string("period").index();
            table.string("idempotency_key").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("usage_counters", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .cascade_on_delete();
            table.string("metric");
            table.string("period");
            table.big_integer("used").default(0);
            table.timestamps();
            table.unique(["organization_id", "metric", "period"]);
        })
        .await
}
