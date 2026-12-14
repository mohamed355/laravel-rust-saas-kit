//! Per-purpose consent of a signed-in user (SPEC-031). Each change appends a
//! decision to the consent history and brings the browser's cookie in line,
//! so optional scripts follow.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::prelude::*;
use serde::Deserialize;

use crate::actions::consents::{self, ConsentSource};
use crate::http::handlers::cookie_consents::{self, Choices};
use crate::models::{ConsentPurpose, User};

/// Route parameters, besides the signed-in user.
#[derive(Deserialize)]
pub struct PurposeParams {
    /// Purpose key.
    pub purpose: String,
}

/// Grants the purpose.
pub async fn update(
    user: Authenticated<User>,
    Params(params): Params<PurposeParams>,
    request: Request,
) -> laravel::Result<Redirect> {
    let purpose = published(&params.purpose)?;
    consents::grant(&user, purpose, ConsentSource::PrivacyPage, &request).await?;

    Ok(Redirect::back().with_cookie(cookie_consents::cookie(
        &decisions(&user, &request, purpose, true).await?,
    )))
}

/// Withdraws the purpose.
pub async fn destroy(
    user: Authenticated<User>,
    Params(params): Params<PurposeParams>,
    request: Request,
) -> laravel::Result<Redirect> {
    let purpose = published(&params.purpose)?;
    consents::withdraw(&user, purpose, ConsentSource::PrivacyPage, &request).await?;

    Ok(Redirect::back().with_cookie(cookie_consents::cookie(
        &decisions(&user, &request, purpose, false).await?,
    )))
}

/// The purpose named in the path, when it is offered. Anything else is a 404.
fn published(key: &str) -> laravel::Result<ConsentPurpose> {
    match consents::published_from_key(key) {
        Some(purpose) => Ok(purpose),
        None => laravel::abort!(404),
    }
}

/// What is in effect in the browser after the change. The recorded decisions
/// already hold it; the browser's cookie may still hold the opposite one.
async fn decisions(user: &User, request: &Request, purpose: ConsentPurpose, granted: bool) -> laravel::Result<Choices> {
    let mut decisions = cookie_consents::in_effect(user, request).await?;
    decisions.insert(purpose.key().to_owned(), granted);

    Ok(decisions)
}
