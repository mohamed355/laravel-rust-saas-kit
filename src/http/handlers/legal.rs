use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::consents;
use crate::config::privacy::Privacy;
use crate::http::handlers::profile;
use crate::models::{LegalDocument, User};

/// Session key holding the path a user was reaching for when asked to accept again.
pub const LEGAL_INTENDED_KEY: &str = "legal.intended";

/// Show.
pub async fn show(Params(key): Params<String>, privacy: Section<Privacy>) -> laravel::Result<Page> {
    let Some(document) = LegalDocument::from_key(&key) else {
        return Err(laravel::abort(404));
    };

    Ok(inertia::render(
        "Legal/Show",
        props! {
            document => document.key(),
            version => document.version(),
            dpo_email => privacy.dpo_email.clone(),
        },
    ))
}

/// Edit.
pub async fn edit(user: Authenticated<User>) -> laravel::Result<Page> {
    let pending = consents::pending_documents(&user).await?;
    let documents: Vec<&str> = pending.iter().map(|document| document.key()).collect();

    Ok(inertia::render(
        "Legal/Accept",
        props! {
            documents,
            "locale" => profile::locale_for(&user).await,
        },
    ))
}

/// Update.
pub async fn update(user: Authenticated<User>, session: Session) -> laravel::Result<Redirect> {
    consents::record_legal_acceptance(&user, &LegalDocument::ALL).await?;

    let intended = session
        .pull::<String>(LEGAL_INTENDED_KEY)
        .filter(|path| is_site_path(path));

    Ok(Redirect::to(intended.as_deref().unwrap_or("/dashboard")))
}

fn is_site_path(path: &str) -> bool {
    path.starts_with('/') && !path.starts_with("//") && !path.contains("\\")
}
