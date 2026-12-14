use laravel::testing::prelude::*;
use laravel::{mail, workflow};
use serde_json::{Value, json};

use app::actions::{account_deletion, data_export};
use app::http::handlers::cookie_consents::COOKIE;
use app::http::handlers::mfa::MFA_VERIFIED_KEY;
use app::models::{AuditLog, ConsentRecord, LegalDocument, User};

const ANALYTICS: &str = "cookies.analytics";
const MARKETING: &str = "cookies.marketing";

/// Application with the cookie banner on.
fn banner_on() -> Application {
    app::testing::configure()
        .with_env("COOKIE_CONSENT_ENABLED", "true")
        .create()
}

fn verified() -> Value {
    json!({ MFA_VERIFIED_KEY: true })
}

async fn records() -> laravel::Result<Vec<ConsentRecord>> {
    ConsentRecord::query().order_by(ConsentRecord::id.asc()).get().await
}

async fn audited(action: &str) -> bool {
    AuditLog::first_where(AuditLog::action.eq(action))
        .await
        .is_ok_and(|entry| entry.is_some())
}

#[laravel::test(app = banner_on)]
async fn a_grant_followed_by_a_withdrawal_shows_the_purpose_as_withdrawn(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let purpose = format!("/profile/privacy/consents/{ANALYTICS}");

    app.put(&purpose)
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_redirect_back_without_errors();

    app.get("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("consents", |consents: Vec<Value>| {
            granted(&consents, ANALYTICS) == Some(true) && granted(&consents, MARKETING).is_none()
        });

    app.delete(&purpose)
        .from("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_redirect_back_without_errors();

    app.get("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("consents", |consents: Vec<Value>| {
            granted(&consents, ANALYTICS) == Some(false)
        });

    // The history keeps both decisions, with the evidence of each.
    let records = records().await?;
    assert_eq!(
        records
            .iter()
            .map(|record| (record.purpose.as_str(), record.granted))
            .collect::<Vec<_>>(),
        vec![(ANALYTICS, true), (ANALYTICS, false)]
    );
    for record in &records {
        assert_eq!(record.user_id, Some(user.id));
        assert_eq!(record.source, "privacy_page");
        assert_eq!(record.policy_version, LegalDocument::Privacy.version());
        assert!(
            record
                .ip_hash
                .as_deref()
                .is_some_and(|hash| hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()))
        );
    }

    assert!(audited("consent.granted").await);
    assert!(audited("consent.withdrawn").await);

    Ok(())
}

#[laravel::test(app = banner_on)]
async fn each_change_brings_the_browser_choice_in_line(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let purpose = format!("/profile/privacy/consents/{MARKETING}");

    app.put(&purpose)
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_redirect()
        .assert_cookie(COOKIE, r#"{"cookies.marketing":true}"#);

    app.delete(&purpose)
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_redirect()
        .assert_cookie(COOKIE, r#"{"cookies.marketing":false}"#);

    Ok(())
}

#[laravel::test(app = banner_on)]
async fn a_purpose_outside_the_published_list_is_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/profile/privacy/consents/cookies.ads")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_not_found();
    app.delete("/profile/privacy/consents/cookies.ads")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_not_found();

    assert!(records().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn the_consent_controls_do_not_exist_while_the_banner_is_off(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(format!("/profile/privacy/consents/{ANALYTICS}"))
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_not_found();

    app.get("/profile/privacy")
        .acting_as(&user)
        .with_session(verified())
        .await
        .assert_ok()
        .assert_inertia()
        .equals("consents", json!([]));

    assert!(records().await?.is_empty());

    Ok(())
}

#[laravel::test(app = banner_on)]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.put(format!("/profile/privacy/consents/{ANALYTICS}"))
        .await
        .assert_redirect_to("/login");
}

#[laravel::test(app = banner_on)]
async fn consents_are_exported_and_erased_with_the_account(app: Application) -> laravel::Result<()> {
    let _workflows = workflow::fake();
    let _mail = mail::fake();
    let user = User::factory().create().await?;
    let user_id = user.id;
    for purpose in [ANALYTICS, MARKETING] {
        app.put(format!("/profile/privacy/consents/{purpose}"))
            .acting_as(&user)
            .with_session(verified())
            .await
            .assert_redirect();
    }

    let export = data_export::collect(&user).await?;
    assert_eq!(
        export["consents"]
            .as_array()
            .expect("consents list")
            .iter()
            .map(|consent| (consent["purpose"].as_str(), consent["granted"].as_bool()))
            .collect::<Vec<_>>(),
        vec![(Some(ANALYTICS), Some(true)), (Some(MARKETING), Some(true))]
    );
    assert!(
        !export.to_string().contains("ip_hash"),
        "the export carries the address hash"
    );

    account_deletion::request(&user).await?;
    let requested_at = User::find_or_fail(user_id)
        .await?
        .deletion_requested_at
        .expect("requested");
    account_deletion::erase(user_id, requested_at).await?;

    assert!(records().await?.is_empty());

    Ok(())
}

/// What the privacy page shows for `purpose`.
fn granted(consents: &[Value], purpose: &str) -> Option<bool> {
    consents
        .iter()
        .find(|consent| consent["purpose"] == purpose)
        .and_then(|consent| consent["granted"].as_bool())
}
