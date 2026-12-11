//! Migration: 01 01 000020 create ai tables. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_provider_configs", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.string("provider").default("fake");
            table.string("model").nullable();
            // AES-256 encrypted with APP_KEY (laravel::crypt); never plain.
            table.text("api_key_encrypted").nullable();
            table.timestamps();
            table.unique(["organization_id"]);
        })
        .await?;

    tx.schema()
        .create("ai_conversations", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("ai_messages", |table| {
            table.id();
            table
                .foreign_id("ai_conversation_id")
                .constrained()
                .cascade_on_delete();
            table.string("role");
            table.text("content");
            table.big_integer("tokens").default(0);
            table.timestamps();
            table.index("ai_conversation_id");
        })
        .await
}
