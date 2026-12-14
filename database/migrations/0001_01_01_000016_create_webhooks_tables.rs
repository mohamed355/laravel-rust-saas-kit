//! Migration: 01 01 000016 create webhooks tables. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("webhook_endpoints", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("url");
            // Signing secret: returned once at creation, never logged or
            // serialized back (see StoredFile/ApiKey patterns).
            table.string("secret");
            table.text("events").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("webhook_deliveries", |table| {
            table.id();
            table
                .foreign_id("webhook_endpoint_id")
                .constrained()
                .cascade_on_delete();
            table.string("event").index();
            table.text("payload");
            table.string("status").default("pending");
            table.integer("attempts").default(0);
            table.integer("response_code").nullable();
            table.timestamps();
        })
        .await
}
