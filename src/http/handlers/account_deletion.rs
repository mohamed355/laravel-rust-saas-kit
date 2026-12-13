use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::account_deletion;
use crate::http::handlers::profile;
use crate::models::User;
use crate::support::i18n;

#[laravel::input]
#[validate(authenticated)]
/// Request account deletion.
pub struct RequestDeletion {
    #[validate(required, current_password)]
    /// Current password.
    pub current_password: Password,
    #[validate(required)]
    /// The word DELETE, typed to confirm.
    pub confirmation: String,
}

/// Store.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    Valid(form): Valid<RequestDeletion>,
) -> laravel::Result<Redirect> {
    if form.confirmation.trim() != "DELETE" {
        invalid!(confirmation => "Type DELETE to confirm the deletion of your account.");
    }
    if user.deletion_requested_at.is_some() {
        invalid!(confirmation => "This account already has a deletion request.");
    }

    let blockers = account_deletion::blockers(&user).await?;
    if !blockers.is_empty() {
        let message = format!(
            "You still own an organization with other members: {}. Transfer its ownership first.",
            blockers.join(", ")
        );
        invalid!(confirmation => message);
    }

    account_deletion::request(&user).await?;
    let locale = profile::locale_for(&user).await;
    auth.logout().await?;

    Ok(Redirect::to("/login").with("status", i18n::deletion_requested_notice(&locale)))
}

/// Destroy.
pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    if !account_deletion::cancel(&user).await? {
        return Ok(Redirect::back());
    }

    let locale = profile::locale_for(&user).await;
    Ok(Redirect::back().with("status", i18n::deletion_withdrawn_notice(&locale)))
}
