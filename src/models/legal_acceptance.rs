use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
/// Legal acceptance.
pub struct LegalAcceptance {
    /// Unique identifier.
    pub id: i64,
    /// User who accepted the document.
    pub user_id: i64,
    /// Document key, one of the keys of [`LegalDocument::ALL`].
    pub document: String,
    /// Version of the document that was accepted.
    pub version: String,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// User.
    pub user: BelongsTo<User>,
}

/// Legal document whose acceptance the application records (SPEC-031).
///
/// A version is bumped in the same commit as the document text in
/// `resources/js/legal.ts`. Every user then accepts the new version at the
/// next navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegalDocument {
    /// Terms of Service.
    Terms,
    /// Privacy Policy.
    Privacy,
}

impl LegalDocument {
    /// Every document, in display order.
    pub const ALL: [LegalDocument; 2] = [LegalDocument::Terms, LegalDocument::Privacy];

    /// Stable key used in URLs and acceptance records.
    pub fn key(self) -> &'static str {
        match self {
            LegalDocument::Terms => "terms",
            LegalDocument::Privacy => "privacy",
        }
    }

    /// Version of the text currently published.
    pub fn version(self) -> &'static str {
        match self {
            LegalDocument::Terms => "2026-12-12",
            LegalDocument::Privacy => "2026-12-12",
        }
    }

    /// Document with this key, if it exists.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|document| document.key() == key)
    }
}

/// Legal acceptance factory.
#[factory(LegalAcceptance)]
pub struct LegalAcceptanceFactory;

impl LegalAcceptanceFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<LegalAcceptance> {
        create!(LegalAcceptance {
            document: LegalDocument::Privacy.key(),
            version: LegalDocument::Privacy.version(),
            user: User::factory(),
        })
    }
}
