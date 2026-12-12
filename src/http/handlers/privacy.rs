use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

use crate::actions::{account_deletion, consents, data_export};
use crate::config::privacy::Privacy;
use crate::http::handlers::{cookie_consents, profile};
use crate::models::User;

/// Show the privacy page: cookie consent, data export, account deletion and
/// e-mail change.
pub async fn show(user: Authenticated<User>, privacy: Section<Privacy>, request: Request) -> laravel::Result<Page> {
    // An expired export waits for the daily prune; until then it must not
    // stand on the page as if it were still being prepared.
    let export = data_export::live(user.id).await?;

    // A request whose grace period is over should have erased the account by now.
    let overdue = user
        .deletion_requested_at
        .is_some_and(|at| at.plus(privacy.account_deletion_grace_days.days()).is_past());

    // What is in effect in this browser, per purpose offered right now.
    let mut in_effect = cookie_consents::in_effect(&user, &request).await?;
    let decisions: Vec<_> = consents::published()
        .into_iter()
        .map(|purpose| {
            json!({
                "purpose": purpose.key(),
                "granted": in_effect.remove(purpose.key()),
            })
        })
        .collect();

    Ok(inertia::render(
        "Privacy/Index",
        props! {
            email => &user.email,
            pending_email => user.pending_email.as_deref(),
            deletion_requested_at => user.deletion_requested_at,
            deletion_overdue => overdue,
            grace_days => privacy.account_deletion_grace_days,
            blockers => account_deletion::blockers(&user).await?,
            consents => decisions,
            export => export.map(|export| json!({
                "id": export.id,
                "ready": export.is_downloadable(),
                "expires_at": export.expires_at,
            })),
            "locale" => profile::locale_for(&user).await,
        },
    ))
}
