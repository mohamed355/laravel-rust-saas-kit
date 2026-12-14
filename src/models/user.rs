use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{LegalAcceptance, LegalDocument};

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
/// User.
pub struct User {
    /// Unique identifier.
    pub id: i64,
    /// Display name.
    pub name: String,
    /// E-mail address.
    pub email: String,
    /// Email verified at.
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    /// Hashed password (never stored or logged in plain text).
    pub password: PasswordHash,
    #[serde(skip)]
    /// Remember token.
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    /// Api token.
    pub api_token: Option<String>,
    #[serde(skip)]
    /// Encrypted TOTP secret.
    pub mfa_secret_encrypted: Option<String>,
    #[default]
    /// Whether TOTP enrollment is complete.
    pub mfa_enabled: bool,
    #[serde(skip)]
    /// Last accepted TOTP counter, preventing replay.
    pub mfa_last_step: Option<i64>,
    #[default]
    /// Is platform admin.
    pub is_platform_admin: bool,
    /// When the user asked for the account to be erased (SPEC-031).
    pub deletion_requested_at: Option<Timestamp>,
    /// E-mail address waiting for confirmation.
    pub pending_email: Option<String>,
    #[serde(skip)]
    /// Hash of the token that confirms the pending e-mail.
    pub email_change_token_hash: Option<String>,
    /// When the e-mail change was requested.
    pub email_change_requested_at: Option<Timestamp>,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[has_many]
    /// Legal acceptances.
    pub legal_acceptances: HasMany<LegalAcceptance>,
}

/// User factory.
#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
        .has(
            User::legal_acceptances,
            LegalAcceptance::factory()
                .count(LegalDocument::ALL.len())
                .sequence(|acceptance, _, index| {
                    let document = LegalDocument::ALL[index];

                    acceptance.document(document.key()).version(document.version())
                }),
        )
    }

    /// Unverified.
    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    /// Platform admin.
    pub fn platform_admin(self) -> Self {
        self.state(|user, _| user.is_platform_admin(true))
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}
