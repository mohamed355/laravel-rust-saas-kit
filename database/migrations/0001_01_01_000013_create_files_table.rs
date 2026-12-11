//! Migration: 01 01 000013 create files table. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("files", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("storage_key").unique();
            table.big_integer("size_bytes").default(0);
            table.string("content_type").nullable();
            table.timestamps();
            table.index(["organization_id", "name"]);
        })
        .await
}
