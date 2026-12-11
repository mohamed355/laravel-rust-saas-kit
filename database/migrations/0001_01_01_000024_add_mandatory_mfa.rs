//! Add encrypted TOTP credentials and one-time recovery codes. Forward-only migration.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.text("mfa_secret_encrypted").nullable();
            table.boolean("mfa_enabled").default(false);
            table.big_integer("mfa_last_step").nullable();
        })
        .await?;

    tx.schema()
        .create("mfa_recovery_codes", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("code_hash").unique();
            table.timestamp("used_at").nullable();
            table.timestamps();
            table.index(["user_id", "used_at"]);
        })
        .await
}
