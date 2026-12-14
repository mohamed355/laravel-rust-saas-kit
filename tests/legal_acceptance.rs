use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{AuditLog, LegalAcceptance, LegalDocument, User};

#[laravel::test]
async fn registration_requires_accepting_the_legal_documents(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "ada@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_back_with_errors(&["terms"]);

    app.assert_database_count("users", 0).await;
    app.assert_database_count("legal_acceptances", 0).await;

    Ok(())
}

#[laravel::test]
async fn registration_records_the_acceptance_of_every_legal_document(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "ada@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
            ("terms", "on"),
        ])
        .await
        .assert_redirect_to("/mfa/setup");

    let user = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("registered");
    let acceptances = LegalAcceptance::query()
        .filter(LegalAcceptance::user_id.eq(user.id))
        .get()
        .await?;
    assert_eq!(acceptances.len(), LegalDocument::ALL.len());
    assert!(app::actions::consents::pending_documents(&user).await?.is_empty());

    assert!(
        AuditLog::first_where(AuditLog::action.eq("legal.accepted"))
            .await?
            .is_some()
    );

    Ok(())
}

#[laravel::test]
async fn users_with_an_outdated_or_missing_acceptance_must_accept_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let user_id = user.id;
    laravel::db::query!(
        "UPDATE legal_acceptances SET version = '2000-01-01' WHERE user_id = {user_id} AND document = 'privacy'"
    )
    .update()
    .await?;
    laravel::db::query!("DELETE FROM legal_acceptances WHERE user_id = {user_id} AND document = 'terms'")
        .delete()
        .await?;

    let blocked = app
        .get("/projects")
        .acting_as(&user)
        .with_session(json!({ app::http::handlers::mfa::MFA_VERIFIED_KEY: true }))
        .await;
    blocked.assert_redirect_to("/legal/accept");

    app.get("/legal/accept")
        .acting_as(&user)
        .with_session(json!({ app::http::handlers::mfa::MFA_VERIFIED_KEY: true }))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Legal/Accept")
        .has_count("documents", 2)
        .contains("documents", "terms")
        .contains("documents", "privacy");

    app.post("/legal/accept")
        .acting_as(&user)
        .with_cookies_from(&blocked)
        .await
        .assert_redirect_to("/projects");

    app.get("/dashboard")
        .acting_as(&user)
        .with_session(json!({ app::http::handlers::mfa::MFA_VERIFIED_KEY: true }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn users_up_to_date_reach_the_dashboard_without_being_asked_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .with_session(json!({ app::http::handlers::mfa::MFA_VERIFIED_KEY: true }))
        .await
        .assert_ok();

    app.assert_database_count("users", 1).await;
    for document in LegalDocument::ALL {
        app.assert_database_has(
            "legal_acceptances",
            json!({ "user_id": user.id, "document": document.key(), "version": document.version() }),
        )
        .await;
    }

    Ok(())
}

#[laravel::test]
async fn legal_documents_are_public_and_unknown_documents_are_not_found(app: Application) {
    app.get("/legal/terms")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Legal/Show")
        .equals("document", "terms")
        .equals("version", LegalDocument::Terms.version());

    app.get("/legal/privacy").await.assert_ok();

    app.get("/legal/unknown").await.assert_not_found();
}

#[laravel::test]
async fn accepting_ignores_an_intended_path_outside_the_site(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/legal/accept")
        .acting_as(&user)
        .with_session(json!({
            app::http::handlers::mfa::MFA_VERIFIED_KEY: true,
            app::http::handlers::legal::LEGAL_INTENDED_KEY: "//evil.example",
        }))
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}
