use laravel::testing::prelude::*;
use serde_json::{Value, json};

use app::http::handlers::cookie_consents::COOKIE;
use app::http::handlers::mfa::MFA_VERIFIED_KEY;
use app::models::{AuditLog, ConsentRecord, LegalDocument, User};

const ANALYTICS: &str = "cookies.analytics";
const MARKETING: &str = "cookies.marketing";
const COOKIE_VALUE: &str = r#"{"cookies.analytics":true,"cookies.marketing":false}"#;

/// Application with the cookie banner on.
fn banner_on() -> Application {
    app::testing::configure()
        .with_env("COOKIE_CONSENT_ENABLED", "true")
        .create()
}

/// A decision for both purposes.
fn choice(granted: &[&'static str]) -> Value {
    let purposes = [ANALYTICS, MARKETING]
        .into_iter()
        .map(|purpose| (purpose.to_owned(), json!(granted.contains(&purpose))))
        .collect::<serde_json::Map<_, _>>();

    json!({ "purposes": purposes })
}

async fn records() -> laravel::Result<Vec<ConsentRecord>> {
    ConsentRecord::query().order_by(ConsentRecord::id.asc()).get().await
}

async fn audited(action: &str) -> bool {
    AuditLog::first_where(AuditLog::action.eq(action))
        .await
        .is_ok_and(|entry| entry.is_some())
}

#[laravel::test]
async fn the_cookie_endpoints_do_not_exist_while_the_banner_is_off(app: Application) -> laravel::Result<()> {
    app.post("/cookie-consent")
        .json(choice(&[ANALYTICS]))
        .await
        .assert_not_found()
        .assert_cookie_missing(COOKIE);
    app.delete("/cookie-consent").await.assert_not_found();

    app.get("/").await.assert_ok().assert_inertia().equals(
        "cookie_consent",
        json!({ "enabled": false, "purposes": [], "choices": null }),
    );

    assert!(records().await?.is_empty());

    Ok(())
}

#[laravel::test(app = banner_on)]
async fn a_visitor_choice_is_kept_in_a_cookie_and_recorded(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_ok().assert_inertia().equals(
        "cookie_consent",
        json!({ "enabled": true, "purposes": [ANALYTICS, MARKETING], "choices": null }),
    );

    let response = app
        .post("/cookie-consent")
        .with_ip([203, 0, 113, 7])
        .header("user-agent", "ConsentBot/1.0")
        .json(choice(&[ANALYTICS]))
        .await;
    response.assert_redirect().assert_cookie(COOKIE, COOKIE_VALUE);

    // Every page then sees the choice, so the banner goes away.
    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("cookie_consent", |consent: Value| {
            consent["enabled"] == true
                && consent["choices"] == serde_json::from_str::<Value>(COOKIE_VALUE).expect("choices")
        });

    let records = records().await?;
    assert_eq!(
        records
            .iter()
            .map(|record| (record.purpose.as_str(), record.granted))
            .collect::<Vec<_>>(),
        vec![(ANALYTICS, true), (MARKETING, false)]
    );
    for record in &records {
        assert_eq!(record.user_id, None);
        assert_eq!(record.source, "cookie_banner");
        assert_eq!(record.policy_version, LegalDocument::Privacy.version());
        assert_eq!(record.user_agent.as_deref(), Some("ConsentBot/1.0"));
        // The evidence holds a keyed hash of the address, never the address.
        let hash = record.ip_hash.as_deref().expect("address hash");
        assert_ne!(hash, "203.0.113.7");
        assert!(hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }

    assert!(audited("consent.granted").await);
    assert!(audited("consent.withdrawn").await);

    Ok(())
}

#[laravel::test(app = banner_on)]
async fn a_request_must_decide_every_published_purpose_and_nothing_else(app: Application) -> laravel::Result<()> {
    for body in [
        json!({ "purposes": { "cookies.ads": true, "cookies.marketing": false } }),
        json!({ "purposes": { "cookies.analytics": true } }),
        json!({ "purposes": {} }),
        json!({}),
    ] {
        app.post("/cookie-consent").json(body).await.assert_unprocessable();
    }

    // Every purpose the application publishes passes validation.
    app.post("/cookie-consent")
        .json(choice(&[ANALYTICS, MARKETING]))
        .await
        .assert_redirect();

    assert_eq!(records().await?.len(), 2);

    Ok(())
}

#[laravel::test(app = banner_on)]
async fn the_banner_choice_of_a_signed_in_user_is_recorded_for_the_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/cookie-consent")
        .acting_as(&user)
        .with_session(json!({ MFA_VERIFIED_KEY: true }))
        .json(choice(&[MARKETING]))
        .await
        .assert_redirect();

    let records = records().await?;
    assert!(records.iter().all(|record| record.user_id == Some(user.id)));

    // The privacy page shows the same state.
    app.get("/profile/privacy")
        .acting_as(&user)
        .with_session(json!({ MFA_VERIFIED_KEY: true }))
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("consents", |consents: Vec<Value>| {
            consents.len() == 2
                && consents
                    .iter()
                    .any(|consent| consent["purpose"] == ANALYTICS && consent["granted"] == false)
                && consents
                    .iter()
                    .any(|consent| consent["purpose"] == MARKETING && consent["granted"] == true)
        });

    Ok(())
}

#[laravel::test(app = banner_on)]
async fn forgetting_the_choice_brings_the_banner_back(app: Application) -> laravel::Result<()> {
    let saved = app.post("/cookie-consent").json(choice(&[ANALYTICS, MARKETING])).await;

    app.delete("/cookie-consent")
        .with_cookies_from(&saved)
        .await
        .assert_redirect()
        .assert_cookie_expired(COOKIE);

    Ok(())
}
