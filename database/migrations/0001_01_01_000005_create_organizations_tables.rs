//! Migration: 01 01 000005 create organizations tables. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.id();
            table.foreign_id("owner_id").references("users").cascade_on_delete();
            table.string("name");
            table.string("slug").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("organization_memberships", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("role").default("member");
            table.timestamps();
            table.unique(["organization_id", "user_id"]);
        })
        .await
}
