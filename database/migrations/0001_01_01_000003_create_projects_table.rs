//! Migration: 01 01 000003 create projects table. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // Nullable now so the Pro upgrade can backfill an organization
            // without rewriting Community data (SPEC-001 FR-005).
            table.big_integer("organization_id").nullable().index();
            table.string("name");
            table.text("description").nullable();
            table.string("status").default("active");
            table.timestamps();
        })
        .await
}
