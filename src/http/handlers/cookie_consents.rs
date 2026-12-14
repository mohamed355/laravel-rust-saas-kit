//! The visitor's choice of optional cookies (SPEC-031). Everything here
//! exists only while `COOKIE_CONSENT_ENABLED` is on: with it off, the
//! application sets essential cookies only.

use std::collections::{BTreeMap, HashMap};

use laravel::cookie::Cookie;
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::actions::consents::{self, ConsentSource};
use crate::config::privacy::Privacy;
use crate::models::{ConsentPurpose, User};

/// Name of the cookie that holds the choice.
pub const COOKIE: &str = "cookie_consent";

/// Decisions by purpose key.
pub type Choices = BTreeMap<String, bool>;

#[laravel::input]
#[validate(anyone)]
/// Decision for every purpose.
pub struct CookieConsentForm {
    #[validate(
        required,
        allowed_keys("cookies.analytics", "cookies.marketing"),
        required_keys("cookies.analytics", "cookies.marketing")
    )]
    /// Whether each purpose is granted.
    pub purposes: HashMap<String, bool>,
}

/// Records the decisions and keeps them in the browser for six months.
pub async fn store(input: ValidRequest<CookieConsentForm>) -> laravel::Result<Redirect> {
    enabled()?;
    let (form, request) = input.into_parts();
    let user: Option<User> = request.user().await?;

    for purpose in ConsentPurpose::ALL {
        if let Some(granted) = form.purposes.get(purpose.key()) {
            consents::record(user.as_ref(), purpose, *granted, ConsentSource::CookieBanner, &request).await?;
        }
    }

    Ok(Redirect::back().with_cookie(cookie(&form.purposes.into_iter().collect())))
}

/// Forgets the choice, so the banner asks again.
pub async fn destroy() -> laravel::Result<Redirect> {
    enabled()?;

    Ok(Redirect::back().without_cookie(COOKIE))
}

/// What a page needs to show the banner or to gate an optional script.
pub fn shared(request: &Request) -> Value {
    let purposes = consents::published();
    let enabled = !purposes.is_empty();

    json!({
        "enabled": enabled,
        "purposes": purposes.iter().map(|purpose| purpose.key()).collect::<Vec<_>>(),
        "choices": if enabled { choices_from(request) } else { None },
    })
}

/// What is in effect in the browser of a signed-in user: the decisions
/// recorded for the account, covered by the choice this browser already holds.
pub async fn in_effect(user: &User, request: &Request) -> laravel::Result<Choices> {
    let mut choices: Choices = consents::current(user)
        .await?
        .into_iter()
        .map(|record| (record.purpose, record.granted))
        .collect();
    if let Some(browser) = choices_from(request) {
        choices.extend(browser);
    }

    Ok(choices)
}

/// Cookie that holds the choices until they expire.
pub fn cookie(choices: &Choices) -> Cookie {
    Cookie::new(
        COOKIE,
        serde_json::to_string(choices).expect("a map of booleans always serializes"),
    )
    .max_age(6.months())
}

/// Choices in the browser's cookie, when it holds valid ones.
pub fn choices_from(request: &Request) -> Option<Choices> {
    request
        .cookie(COOKIE)
        .and_then(|cookie| serde_json::from_str(&cookie).ok())
}

/// The endpoints exist only while the banner is on.
fn enabled() -> laravel::Result<()> {
    if laravel::config().section::<Privacy>().cookie_consent_enabled {
        Ok(())
    } else {
        laravel::abort!(404)
    }
}
