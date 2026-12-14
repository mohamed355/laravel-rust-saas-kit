//! Migration: 01 01 000009 create organization invitations table. Forward-only; never edit after release.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organization_invitations", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .cascade_on_delete();
            table.string("email");
            table.string("role").default("member");
            // Only the SHA-256 hash of the invitation token is stored.
            table.string("token_hash").unique();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.timestamps();
            table.index(["organization_id", "email"]);
        })
        .await
}
