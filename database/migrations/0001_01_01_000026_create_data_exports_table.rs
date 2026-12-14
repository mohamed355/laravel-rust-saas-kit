//! Migration: 01 01 000026 create data exports table. Forward-only; never edit after release.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("data_exports", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("path").nullable();
            table.timestamp("expires_at");
            table.timestamps();
            table.index(["user_id", "expires_at"]);
        })
        .await
}
