use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use sha2::{Digest, Sha256};

use crate::http::handlers::mfa::{MFA_PENDING_USER_KEY, MFA_REMEMBER_KEY};
use crate::models::{LegalDocument, User};
#[cfg(feature = "pro")]
use crate::workflows::onboard_user::OnboardUser;

#[laravel::input]
#[validate(anyone)]
/// Login form.
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    /// E-mail address.
    pub email: String,
    #[validate(required)]
    /// Hashed password (never stored or logged in plain text).
    pub password: Password,
    #[serde(default)]
    /// Remember.
    pub remember: bool,
}

#[laravel::input]
#[validate(anyone)]
/// Register form.
pub struct RegisterForm {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    /// E-mail address.
    pub email: String,
    #[validate(required, password, confirmed)]
    /// Hashed password (never stored or logged in plain text).
    pub password: Password,
    #[validate(accepted)]
    /// Acceptance of the current Terms of Service and Privacy Policy.
    pub terms: bool,
}

#[laravel::auth::page(login)]
/// Show login.
pub async fn show_login() -> Page {
    inertia::render("auth/Login", props! {})
}

/// Login.
pub async fn login(auth: Auth<User>, session: Session, form: Valid<LoginForm>) -> laravel::Result<Redirect> {
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        let email_hash = hex::encode(Sha256::digest(form.email.to_lowercase().as_bytes()));
        let audit_key = format!("auth.login_failed:{email_hash}");
        let audit_limit = Limit::per(1, 10.minutes());
        if rate_limit::check(&audit_key, audit_limit).await?.is_ok() {
            rate_limit::hit(&audit_key, audit_limit).await?;
            crate::actions::audit::record(None, None, "auth.login_failed", "session", None).await?;
        }
        laravel::validation::invalid!(email => "These credentials do not match our records.");
    };
    session.regenerate()?;
    session.put(MFA_PENDING_USER_KEY, user.id);
    session.put(MFA_REMEMBER_KEY, form.remember);

    Ok(Redirect::to(if user.mfa_enabled {
        "/mfa/challenge"
    } else {
        "/mfa/setup"
    }))
}

/// Show register.
pub async fn show_register() -> Page {
    inertia::render("auth/Register", props! {})
}

/// Register.
pub async fn register(
    session: Session,
    verification: EmailVerification<User>,
    form: Valid<RegisterForm>,
) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    crate::actions::consents::record_legal_acceptance(&user, &LegalDocument::ALL).await?;

    session.regenerate()?;
    session.put(MFA_PENDING_USER_KEY, user.id);
    session.put(MFA_REMEMBER_KEY, false);

    verification.send_link(&user).await?;

    // Durable onboarding (SPEC-013, Pro): unique per user so duplicate
    // submissions never start a second run.
    #[cfg(feature = "pro")]
    OnboardUser { user_id: user.id }
        .start()
        .unique(format!("onboard.{}", user.id))
        .await?;

    Ok(Redirect::to("/mfa/setup"))
}

/// Logout.
pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    let user_id = auth.user().await?.map(|user| user.id);
    auth.logout().await?;

    if let Some(user_id) = user_id {
        crate::actions::audit::record(Some(user_id), None, "auth.logout", "session", None).await?;
    }

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
