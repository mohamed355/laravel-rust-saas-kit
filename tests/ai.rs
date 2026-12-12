#![cfg(feature = "pro")]
use laravel::testing::prelude::*;

use app::actions::metering;
use app::models::User;
use app::support::ai;
use app::support::tenancy::TenantContext;

#[laravel::test]
async fn fake_provider_is_forbidden_in_production(app: Application) {
    let _ = &app;
    assert!(ai::configured_provider("production").is_err());
    assert!(ai::configured_provider("local").is_ok());
}

#[laravel::test]
async fn chat_answers_via_fake_provider_and_meters_tokens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/ai/chat")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "message": "Hello gateway" }))
        .await
        .assert_ok()
        .assert_json(json!({ "provider": "fake" }));

    let organization = app::actions::tenancy::ensure_initial_organization(&user).await?;
    let used = metering::used_in_period(organization.id, "ai.tokens.monthly", &metering::current_period()).await?;
    assert!(used > 0);

    app.get("/ai")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_chat(app: Application) {
    app.post("/api/v1/ai/chat")
        .json(json!({ "message": "hi" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn byok_keys_are_encrypted_and_conversations_persist(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let configured = app
        .put("/api/v1/ai/config")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({
            "provider": "openai-compatible",
            "model": "gpt-test",
            "api_key": "sk-super-secret-value"
        }))
        .await;
    configured
        .assert_ok()
        .assert_json(json!({ "provider": "openai-compatible", "key_configured": true }));
    // The key itself is never echoed back.
    assert!(!configured.text().contains("sk-super-secret-value"));

    let organization = app::actions::tenancy::ensure_initial_organization(&user).await?;
    let tenant = TenantContext::for_user(&user, organization.id).await?.unwrap();
    let stored = tenant
        .transaction(async |_| {
            app::models::AiProviderConfig::first_where(
                app::models::AiProviderConfig::organization_id.eq(organization.id),
            )
            .await
        })
        .await?
        .unwrap();
    let encrypted = stored.api_key_encrypted.unwrap();
    assert!(!encrypted.contains("sk-super-secret-value"));
    assert_eq!(laravel::crypt::decrypt_string(&encrypted)?, "sk-super-secret-value");

    // Back to the fake provider for the chat itself.
    app.put("/api/v1/ai/config")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "provider": "fake" }))
        .await
        .assert_ok();

    let first = app
        .post("/api/v1/ai/chat")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "message": "Start a conversation" }))
        .await;
    first.assert_ok();
    let conversation_id = first.json()["conversation_id"].as_i64().unwrap();

    app.post("/api/v1/ai/chat")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "message": "Continue it", "conversation_id": conversation_id }))
        .await
        .assert_ok();

    let messages = app::models::AiMessage::query()
        .filter(app::models::AiMessage::ai_conversation_id.eq(conversation_id))
        .get()
        .await?;
    assert_eq!(messages.len(), 4); // user, assistant, user, assistant

    // Foreign conversations are hidden.
    let outsider = User::factory().create().await?;
    app.post("/api/v1/ai/chat")
        .acting_as(&outsider)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "message": "intrude", "conversation_id": conversation_id }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn chat_stream_returns_a_streamed_reply(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/api/v1/ai/chat/stream")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "message": "Stream me please" }))
        .await;
    response.assert_ok();
    assert!(response.text().contains("[fake provider]"));

    Ok(())
}
