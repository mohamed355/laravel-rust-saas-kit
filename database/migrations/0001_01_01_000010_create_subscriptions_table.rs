//! Migration: 01 01 000010 create subscriptions table. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscriptions", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .cascade_on_delete();
            table.string("plan_slug").index();
            table.string("status").default("trialing");
            table.string("provider").default("fake");
            table.string("provider_customer_id").nullable();
            table.string("provider_subscription_id").nullable().unique();
            table.timestamp("current_period_end").nullable();
            table.timestamps();
        })
        .await
}
