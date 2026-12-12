use laravel::model::model;
use laravel::time::Timestamp;

/// One consent decision, kept as it happened (SPEC-031). Rows are never
/// changed, and never deleted one by one: the newest row of a purpose is its
/// current state. A visitor's rows go together when their retention ends; a
/// user's rows go with the account.
#[model]
/// Consent record.
pub struct ConsentRecord {
    /// Unique identifier.
    pub id: i64,
    /// User who decided, when signed in. A visitor's records have none.
    pub user_id: Option<i64>,
    /// Purpose key, one of [`ConsentPurpose::key`].
    pub purpose: String,
    /// Whether consent was given. `false` covers a refusal and a withdrawal.
    pub granted: bool,
    /// Where the decision was made, such as `privacy_page` or `cookie_banner`.
    pub source: String,
    /// Version of the privacy policy in force when the decision was made.
    pub policy_version: String,
    /// Keyed hash of the IP address. The address itself is never stored.
    pub ip_hash: Option<String>,
    /// User agent of the request.
    pub user_agent: Option<String>,
    /// When the decision was recorded.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,
}

/// Purpose a person can consent to. A module that adds an optional cookie or
/// a third-party script adds its purpose here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsentPurpose {
    /// Analytics, such as traffic measurement.
    Analytics,
    /// Marketing, such as advertising and remarketing.
    Marketing,
}

impl ConsentPurpose {
    /// Every purpose, in display order.
    pub const ALL: [ConsentPurpose; 2] = [ConsentPurpose::Analytics, ConsentPurpose::Marketing];

    /// Stable key used in records, cookies and the interface.
    pub fn key(self) -> &'static str {
        match self {
            ConsentPurpose::Analytics => "cookies.analytics",
            ConsentPurpose::Marketing => "cookies.marketing",
        }
    }

    /// Purpose with this key, if it exists.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|purpose| purpose.key() == key)
    }
}
