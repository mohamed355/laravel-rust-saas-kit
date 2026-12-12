//! Consents (SPEC-031): acceptance of the legal documents, and the record of
//! each consent decision.

use std::net::IpAddr;

use hmac::{Hmac, KeyInit, Mac};
use laravel::crypt::Encrypter;
use laravel::http::Request;
use laravel::model::create;
use sha2::Sha256;

use crate::actions::audit;
use crate::config::privacy::Privacy;
use crate::models::{ConsentPurpose, ConsentRecord, LegalAcceptance, LegalDocument, User};

type HmacSha256 = Hmac<Sha256>;

/// Records that the user accepted each document at its current version.
pub async fn record_legal_acceptance(user: &User, documents: &[LegalDocument]) -> laravel::Result<()> {
    for document in documents {
        create!(LegalAcceptance {
            user,
            document: document.key(),
            version: document.version(),
        })
        .await?;
    }

    audit::record(Some(user.id), None, "legal.accepted", "legal_acceptance", None).await
}

/// Documents whose current version the user has not accepted yet.
pub async fn pending_documents(user: &User) -> laravel::Result<Vec<LegalDocument>> {
    let acceptances = LegalAcceptance::query()
        .filter(LegalAcceptance::user_id.eq(user.id))
        .order_by(LegalAcceptance::id.desc())
        .get()
        .await?;

    let mut pending = Vec::new();

    for document in LegalDocument::ALL {
        let latest = acceptances
            .iter()
            .find(|acceptance| acceptance.document == document.key());

        if latest.map(|acceptance| acceptance.version.as_str()) != Some(document.version()) {
            pending.push(document);
        }
    }

    Ok(pending)
}

/// Where a consent decision was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsentSource {
    /// The privacy page of a signed-in user.
    PrivacyPage,
    /// The cookie banner.
    CookieBanner,
}

impl ConsentSource {
    /// Stable key stored with the decision.
    pub fn key(self) -> &'static str {
        match self {
            ConsentSource::PrivacyPage => "privacy_page",
            ConsentSource::CookieBanner => "cookie_banner",
        }
    }
}

/// Purposes offered right now. Consent is asked for only while the cookie
/// banner is on: with it off, the application sets essential cookies only, and
/// every purpose is a cookie purpose.
pub fn published() -> Vec<ConsentPurpose> {
    if laravel::config().section::<Privacy>().cookie_consent_enabled {
        ConsentPurpose::ALL.to_vec()
    } else {
        Vec::new()
    }
}

/// The purpose with this key, when it is offered right now.
pub fn published_from_key(key: &str) -> Option<ConsentPurpose> {
    ConsentPurpose::from_key(key).filter(|purpose| published().contains(purpose))
}

/// Records that the user granted the purpose.
pub async fn grant(
    user: &User,
    purpose: ConsentPurpose,
    source: ConsentSource,
    request: &Request,
) -> laravel::Result<()> {
    record(Some(user), purpose, true, source, request).await
}

/// Records that the user withdrew the purpose.
pub async fn withdraw(
    user: &User,
    purpose: ConsentPurpose,
    source: ConsentSource,
    request: &Request,
) -> laravel::Result<()> {
    record(Some(user), purpose, false, source, request).await
}

/// The user's newest decision for each purpose they have decided about.
pub async fn current(user: &User) -> laravel::Result<Vec<ConsentRecord>> {
    let mut current = Vec::new();

    for purpose in ConsentPurpose::ALL {
        if let Some(record) = ConsentRecord::query()
            .filter(ConsentRecord::user_id.eq(user.id))
            .filter(ConsentRecord::purpose.eq(purpose.key()))
            .order_by(ConsentRecord::id.desc())
            .first()
            .await?
        {
            current.push(record);
        }
    }

    Ok(current)
}

/// Appends one decision with its evidence, and audits it. A visitor's record
/// has no user.
pub async fn record(
    user: Option<&User>,
    purpose: ConsentPurpose,
    granted: bool,
    source: ConsentSource,
    request: &Request,
) -> laravel::Result<()> {
    let record = create!(ConsentRecord {
        user_id: user.map(|user| user.id),
        purpose: purpose.key(),
        granted,
        source: source.key(),
        policy_version: LegalDocument::Privacy.version(),
        ip_hash: ip_hash(&request.ip())?,
        user_agent: request
            .header("user-agent")
            .map(|agent| agent.chars().take(255).collect::<String>()),
    })
    .await?;

    audit::record(
        user.map(|user| user.id),
        None,
        if granted {
            "consent.granted"
        } else {
            "consent.withdrawn"
        },
        "consent_record",
        Some(record.id),
    )
    .await
}

/// HMAC-SHA256 of the address under the application key. The prefix keeps the
/// hash distinct from anything else signed with that key.
fn ip_hash(ip: &IpAddr) -> laravel::Result<String> {
    let app = laravel::config().app.clone();
    let key = app
        .key
        .as_deref()
        .ok_or_else(|| laravel::Error::msg("APP_KEY is not set"))?;
    let key = Encrypter::new(key, app.cipher).map_err(|error| laravel::Error::msg(error.to_string()))?;

    let mut mac = HmacSha256::new_from_slice(key.key()).expect("HMAC takes a key of any length");
    mac.update(b"consent-record-ip");
    mac.update(ip.to_string().as_bytes());

    Ok(hex::encode(mac.finalize().into_bytes()))
}
