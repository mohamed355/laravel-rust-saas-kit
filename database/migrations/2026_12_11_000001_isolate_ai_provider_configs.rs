//! Scope AI provider settings to a transaction-local organization.

use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE POLICY ai_provider_configs_tenant_scope ON ai_provider_configs
        USING (organization_id::text = current_setting('saas.tenant_id', true))
        WITH CHECK (organization_id::text = current_setting('saas.tenant_id', true))"
    )
    .statement()
    .await?;
    db::query!(tx, "ALTER TABLE ai_provider_configs ENABLE ROW LEVEL SECURITY")
        .statement()
        .await?;
    db::query!(tx, "ALTER TABLE ai_provider_configs FORCE ROW LEVEL SECURITY")
        .statement()
        .await?;
    Ok(())
}
