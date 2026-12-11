//! Encrypt existing webhook signing secrets at rest. Forward-only migration.

use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("webhook_endpoints", |table| {
            table.text("secret_encrypted").nullable();
        })
        .await?;

    let mut last_id = 0_i64;

    loop {
        let rows = db::query!(
            tx,
            "SELECT id, secret FROM webhook_endpoints WHERE id > {last_id} ORDER BY id LIMIT 500"
        )
        .select()
        .await?;

        if rows.is_empty() {
            break;
        }

        for row in rows {
            let id: i64 = row.try_get("id")?;
            let secret: String = row.try_get("secret")?;
            let encrypted = laravel::crypt::encrypt_string(&secret)?;

            db::query!(
                tx,
                "UPDATE webhook_endpoints SET secret_encrypted = {encrypted} WHERE id = {id}"
            )
                .statement()
                .await?;
            last_id = id;
        }
    }

    tx.schema()
        .alter("webhook_endpoints", |table| {
            table.drop_column("secret");
        })
        .await
}
