//! Migration: 01 01 000025 create legal acceptances table. Forward-only; never edit after release.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("legal_acceptances", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("document");
            table.string("version");
            table.timestamps();
            table.index(["user_id", "document"]);
        })
        .await
}
