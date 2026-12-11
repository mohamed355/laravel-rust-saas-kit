//! Replace retained provider payloads with SHA-256 digests. Forward-only migration.

use laravel::db::{self, Transaction};
use sha2::{Digest, Sha256};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("incoming_webhook_events", |table| {
            table.string("payload_hash").nullable();
        })
        .await?;

    let mut last_id = 0_i64;

    loop {
        let rows = db::query!(
            tx,
            "SELECT id, payload FROM incoming_webhook_events WHERE id > {last_id} ORDER BY id LIMIT 500"
        )
        .select()
        .await?;

        if rows.is_empty() {
            break;
        }

        for row in rows {
            let id: i64 = row.try_get("id")?;
            let payload: String = row.try_get("payload")?;
            let payload_hash = hex::encode(Sha256::digest(payload.as_bytes()));

            db::query!(tx, "UPDATE incoming_webhook_events SET payload_hash = {payload_hash} WHERE id = {id}")
                .statement()
                .await?;
            last_id = id;
        }
    }

    tx.schema()
        .alter("incoming_webhook_events", |table| {
            table.drop_column("payload");
        })
        .await
}
