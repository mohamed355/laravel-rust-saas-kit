//! Migration: 01 01 000015 create api keys table. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("api_keys", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            // Only the SHA-256 hash is stored; the token shows once.
            table.string("token_hash").unique();
            table.text("scopes").nullable();
            table.timestamp("expires_at").nullable();
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await
}
