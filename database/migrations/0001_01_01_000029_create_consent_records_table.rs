//! Migration: 01 01 000029 create consent records table. Forward-only; never edit after release.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("consent_records", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
            table.string("purpose");
            table.boolean("granted");
            table.string("source");
            table.string("policy_version");
            table.string("ip_hash").nullable();
            table.string("user_agent").nullable();
            table.timestamps();
            table.index(["user_id", "purpose"]);
            table.index("created_at");
        })
        .await
}
