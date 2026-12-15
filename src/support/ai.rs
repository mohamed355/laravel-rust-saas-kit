//! Optional AI gateway (SPEC-023). Never a core dependency: the kit runs
//! fully with no provider configured. Real providers need credentials
//! from the environment; the fake provider is for local demos/tests and
//! is forbidden in production, like the fake payment provider.

use laravel::http::client;
use serde_json::json;

/// Completion.
pub struct Completion {
    /// Text.
    pub text: String,
    /// Tokens.
    pub tokens: i64,
}

/// Ai provider.
pub trait AiProvider {
    /// Display name.
    fn name(&self) -> &'static str;
    /// Is fake.
    fn is_fake(&self) -> bool {
        false
    }
}

/// Fake ai provider.
pub struct FakeAiProvider;

impl FakeAiProvider {
    /// Complete.
    pub fn complete(message: &str) -> Completion {
        let tokens = ((message.len() as i64) / 4).max(1) + 16;
        Completion {
            text: format!(
                "[fake provider] I received {} characters. Configure AI_PROVIDER with real credentials for live answers.",
                message.len()
            ),
            tokens,
        }
    }
}

/// OpenAI-compatible chat completions against a configurable base URL
/// (`AI_BASE_URL`, `AI_API_KEY`, `AI_MODEL`). Any endpoint speaking the
/// OpenAI chat shape works; nothing provider-specific is hard-coded.
pub struct OpenAiCompatibleProvider {
    /// Base url.
    pub base_url: String,
    /// Api key.
    pub api_key: String,
    /// Model.
    pub model: String,
}

impl OpenAiCompatibleProvider {
    /// Complete.
    pub async fn complete(&self, message: &str) -> laravel::Result<Completion> {
        self.complete_messages(&[("user".to_string(), message.to_string())])
            .await
    }

    /// Complete messages.
    pub async fn complete_messages(&self, messages: &[(String, String)]) -> laravel::Result<Completion> {
        let history: Vec<serde_json::Value> = messages
            .iter()
            .map(|(role, content)| json!({ "role": role, "content": content }))
            .collect();

        let response = client::post(format!("{}/chat/completions", self.base_url))
            .header("authorization", format!("Bearer {}", self.api_key))
            .json(json!({
                "model": self.model,
                "messages": history,
            }))
            .await?;

        let body: serde_json::Value = response.json()?;
        let text = body["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let tokens = body["usage"]["total_tokens"].as_i64().unwrap_or(0);

        Ok(Completion { text, tokens })
    }
}

/// Resolves the configured provider. Returns a human-readable refusal
/// when the requested setup cannot run (production fake, missing keys).
pub fn configured_provider(app_env: &str) -> Result<ConfiguredProvider, String> {
    let (configured_provider, configured_base, configured_key, configured_model) = {
        let root = laravel::config();
        let config = root.section::<crate::config::services::Ai>();
        (
            config.provider.clone(),
            config.base_url.clone(),
            config.api_key.clone(),
            config.model.clone(),
        )
    };
    let provider = configured_provider
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "fake".to_string());

    match provider.as_str() {
        "fake" => {
            if app_env == "production" {
                return Err("The fake AI provider is forbidden in production; configure a real provider.".to_string());
            }
            Ok(ConfiguredProvider::Fake)
        }
        "openai-compatible" => {
            let base_url = configured_base
                .filter(|value| !value.is_empty())
                .ok_or("AI_BASE_URL is not configured".to_string())?;
            let api_key = configured_key
                .filter(|value| !value.is_empty())
                .ok_or("AI_API_KEY is not configured".to_string())?;
            let model = configured_model
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| "gpt-4o-mini".to_string());
            Ok(ConfiguredProvider::OpenAiCompatible(OpenAiCompatibleProvider {
                base_url,
                api_key,
                model,
            }))
        }
        other => Err(format!("Unknown AI_PROVIDER: {other}")),
    }
}

/// Configured provider.
pub enum ConfiguredProvider {
    /// Fake.
    Fake,
    /// Open ai compatible.
    OpenAiCompatible(OpenAiCompatibleProvider),
}

impl ConfiguredProvider {
    /// Display name.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Fake => "fake",
            Self::OpenAiCompatible(_) => "openai-compatible",
        }
    }

    /// Complete.
    pub async fn complete(&self, message: &str) -> laravel::Result<Completion> {
        match self {
            Self::Fake => Ok(FakeAiProvider::complete(message)),
            Self::OpenAiCompatible(provider) => provider.complete(message).await,
        }
    }

    /// Complete messages.
    pub async fn complete_messages(&self, messages: &[(String, String)]) -> laravel::Result<Completion> {
        match self {
            Self::Fake => {
                let last = messages.last().map(|(_, content)| content.as_str()).unwrap_or_default();
                Ok(FakeAiProvider::complete(last))
            }
            Self::OpenAiCompatible(provider) => provider.complete_messages(messages).await,
        }
    }
}

/// Resolves the provider for one organization: its BYOK configuration
/// wins over environment defaults. Encrypted keys are decrypted with
/// the application key and never leave this function unencrypted.
pub async fn provider_for_organization(
    tenant: &crate::support::tenancy::TenantContext,
    app_env: &str,
) -> Result<ConfiguredProvider, String> {
    let config = tenant
        .transaction(async |_| {
            crate::models::AiProviderConfig::first_where(
                crate::models::AiProviderConfig::organization_id.eq(tenant.organization.id),
            )
            .await
        })
        .await
        .map_err(|_| "AI provider configuration could not be loaded".to_string())?;

    let Some(config) = config else {
        return configured_provider(app_env);
    };

    match config.provider.as_str() {
        "fake" => {
            if app_env == "production" {
                return Err("The fake AI provider is forbidden in production.".to_string());
            }
            Ok(ConfiguredProvider::Fake)
        }
        "openai-compatible" => {
            let api_key = config
                .api_key_encrypted
                .as_deref()
                .ok_or("AI provider has no API key configured")?;
            let api_key = laravel::crypt::decrypt_string(api_key)
                .map_err(|_| "Stored AI API key cannot be decrypted".to_string())?;
            let base_url = std::env::var("AI_BASE_URL").unwrap_or_else(|_| "https://api.openai.com/v1".to_string());
            let model = config.model.clone().unwrap_or_else(|| "gpt-4o-mini".to_string());

            Ok(ConfiguredProvider::OpenAiCompatible(OpenAiCompatibleProvider {
                base_url,
                api_key,
                model,
            }))
        }
        other => Err(format!("Unknown AI provider in organization config: {other}")),
    }
}
