use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::{Dates, ToSpan};
use laravel::validation::invalid;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::actions::audit;
use crate::http::handlers::profile;
use crate::mail::privacy::EmailChangeRequested;
use crate::models::User;

/// Minutes a confirmation link stays valid.
const CONFIRMATION_MINUTES: i64 = 60;

#[laravel::input]
#[validate(authenticated)]
/// Request e-mail change.
pub struct RequestEmailChange {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    /// New e-mail address.
    pub email: String,
    #[validate(required, current_password)]
    /// Current password.
    pub current_password: Password,
}

/// Store.
pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<RequestEmailChange>,
) -> laravel::Result<Redirect> {
    if form.email.eq_ignore_ascii_case(&user.email) {
        invalid!(email => "This is already your e-mail address.");
    }
    if User::query()
        .filter(User::email.eq(form.email.as_str()))
        .first()
        .await?
        .is_some()
    {
        invalid!(email => "This e-mail address is already in use.");
    }

    let token = laravel::str::random(40);
    update!(user {
        pending_email: Some(form.email.clone()),
        email_change_token_hash: Some(token_hash(&token)),
        email_change_requested_at: Some(laravel::now().timestamp()),
    })
    .await?;

    audit::record(
        Some(user.id),
        None,
        "privacy.email_change_requested",
        "user",
        Some(user.id),
    )
    .await?;

    laravel::mail::to(form.email.as_str())
        .queue(EmailChangeRequested {
            confirm_url: laravel::url::to(&format!("/email/confirm/{}/{}", user.id, token)),
            locale: profile::locale_for(&user).await,
        })
        .await?;

    // The privacy page shows the pending address, so no extra flash is needed.
    Ok(Redirect::back())
}

/// Route parameters of the confirmation link, besides the bound user.
#[derive(Deserialize)]
pub struct ConfirmParams {
    /// Confirmation token from the link.
    pub token: String,
}

/// Confirm.
pub async fn confirm(user: User, Params(params): Params<ConfirmParams>) -> laravel::Result<Page> {
    let new_email = apply_email_change(&user, &params.token).await?;

    if new_email.is_some() {
        audit::record(Some(user.id), None, "privacy.email_changed", "user", Some(user.id)).await?;
    }

    Ok(inertia::render("Privacy/EmailConfirmed", props! { email => new_email }))
}

/// Moves the pending address to the account when the token matches and the
/// request is still fresh. Returns the new address, or `None` when nothing changed.
async fn apply_email_change(user: &User, token: &str) -> laravel::Result<Option<String>> {
    let Some(pending_email) = user.pending_email.clone() else {
        return Ok(None);
    };
    let fresh = user
        .email_change_requested_at
        .is_some_and(|at| !at.plus(CONFIRMATION_MINUTES.minutes()).is_past());
    let hash = token_hash(token);
    if !fresh || user.email_change_token_hash.as_deref() != Some(hash.as_str()) {
        return Ok(None);
    }

    // The address may have been taken while the link was out.
    let taken = User::query()
        .filter(User::email.eq(pending_email.as_str()))
        .filter(User::id.ne(user.id))
        .first()
        .await?
        .is_some();
    if taken {
        return Ok(None);
    }

    let user_id = user.id;
    let now = laravel::now().timestamp();
    let applied = db::query!(
        "UPDATE users SET email = {pending_email}, email_verified_at = {now}, pending_email = NULL, email_change_token_hash = NULL, email_change_requested_at = NULL, updated_at = CURRENT_TIMESTAMP
         WHERE id = {user_id} AND email_change_token_hash = {hash}"
    )
    .update()
    .await?;

    Ok((applied == 1).then_some(pending_email))
}

/// Only the hash of a confirmation token is stored, as with invitations.
fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}
