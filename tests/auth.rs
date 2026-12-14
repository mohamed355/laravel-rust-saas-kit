use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{AuditLog, User};
use totp_rs::{Builder, Secret};

#[laravel::test]
async fn registration_requires_mfa_enrollment_before_dashboard(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "ada@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
            ("terms", "on"),
        ])
        .await;

    response.assert_redirect_to("/mfa/setup").assert_guest();

    app.get("/mfa/setup")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("auth/MfaSetup")
        .has("secret")
        .has("provisioningUri");

    Ok(())
}

#[laravel::test]
async fn login_requires_mfa_enrollment_before_dashboard(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/mfa/setup").assert_guest();

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/mfa/setup");

    Ok(())
}

#[laravel::test]
async fn existing_password_only_session_must_log_in_again_before_mfa(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let blocked = app.get("/dashboard").acting_as(&user).await;
    blocked.assert_redirect_to("/login");

    app.get("/login")
        .with_cookies_from(&blocked)
        .await
        .assert_ok()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn completing_mfa_enrollment_allows_access_and_persists_no_plain_secret(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/mfa/setup").assert_guest();

    let setup = app.get("/mfa/setup").with_cookies_from(&login).await;
    setup.assert_inertia().component("auth/MfaSetup").has("secret");

    let user_id = user.id;
    let encrypted_secret = laravel::db::query!("SELECT mfa_secret_encrypted FROM users WHERE id = {user_id}")
        .select_one()
        .await?
        .expect("setup secret persisted")
        .try_get::<String>("mfa_secret_encrypted")?;
    let secret = laravel::crypt::decrypt_string(&encrypted_secret)?;
    let totp = Builder::new()
        .with_secret(Secret::try_from_base32(&secret).unwrap())
        .with_account_name(user.email.as_str())
        .with_issuer(Some("Laravel Rust SaaS Kit"))
        .build()
        .unwrap();
    let code = totp.generate_current().to_string();

    let completed = app
        .post("/mfa/setup")
        .with_cookies_from(&setup)
        .form([("code", code.as_str())])
        .await;
    completed
        .assert_inertia()
        .component("auth/MfaRecoveryCodes")
        .has_count("recoveryCodes", 8);

    app.get("/dashboard").with_cookies_from(&completed).await.assert_ok();

    let user_row = laravel::db::query!("SELECT mfa_enabled FROM users WHERE id = {user_id}")
        .select_one()
        .await?
        .expect("user exists");
    assert!(user_row.try_get::<bool>("mfa_enabled")?);

    Ok(())
}

#[laravel::test]
async fn mfa_challenge_rejects_a_replayed_totp_counter(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let user_id = user.id;
    let secret = Secret::generate().to_base32();
    let encrypted = laravel::crypt::encrypt_string(&secret)?;
    laravel::db::query!("UPDATE users SET mfa_secret_encrypted = {encrypted}, mfa_enabled = true WHERE id = {user_id}")
        .update()
        .await?;
    let totp = Builder::new()
        .with_secret(Secret::try_from_base32(secret).unwrap())
        .with_account_name(user.email.as_str())
        .with_issuer(Some("Laravel Rust SaaS Kit"))
        .build()
        .unwrap();
    let code = totp.generate_current().to_string();

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/mfa/challenge").assert_guest();

    let verified = app
        .post("/mfa/challenge")
        .with_cookies_from(&login)
        .form([("code", code.as_str())])
        .await;
    verified.assert_redirect_to("/dashboard").assert_authenticated_as(&user);
    assert!(
        AuditLog::first_where(AuditLog::action.eq("auth.login"))
            .await?
            .is_some()
    );

    let logout = app.post("/logout").with_cookies_from(&verified).await;
    let next_login = app
        .post("/login")
        .with_cookies_from(&logout)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    let replay = app
        .post("/mfa/challenge")
        .with_cookies_from(&next_login)
        .from("/mfa/challenge")
        .form([("code", code.as_str())])
        .await;
    replay.assert_redirect_back_with_errors(&["code"]);

    Ok(())
}

#[laravel::test]
async fn mfa_recovery_codes_are_consumed_once(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let user_id = user.id;
    let secret = Secret::generate().to_base32();
    let encrypted = laravel::crypt::encrypt_string(&secret)?;
    laravel::db::query!("UPDATE users SET mfa_secret_encrypted = {encrypted}, mfa_enabled = true WHERE id = {user_id}")
        .update()
        .await?;
    let code = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let code_hash = app::support::mfa::recovery_code_hash(code);
    laravel::db::query!("INSERT INTO mfa_recovery_codes (user_id, code_hash, created_at, updated_at) VALUES ({user_id}, {code_hash}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)")
        .insert()
        .await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    let verified = app
        .post("/mfa/challenge")
        .with_cookies_from(&login)
        .form([("code", code)])
        .await;
    verified.assert_redirect_to("/dashboard");

    let used_at = laravel::db::query!("SELECT used_at FROM mfa_recovery_codes WHERE user_id = {user_id}")
        .select_one()
        .await?
        .expect("recovery code persisted")
        .try_get::<Option<laravel::time::Timestamp>>("used_at")?;
    assert!(used_at.is_some());

    let logout = app.post("/logout").with_cookies_from(&verified).await;
    let next_login = app
        .post("/login")
        .with_cookies_from(&logout)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    app.post("/mfa/challenge")
        .with_cookies_from(&next_login)
        .from("/mfa/challenge")
        .form([("code", code)])
        .await
        .assert_redirect_back_with_errors(&["code"]);

    Ok(())
}

#[laravel::test]
async fn mfa_guesses_are_limited_per_account_across_ip_addresses(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let user_id = user.id;
    let secret = Secret::generate().to_base32();
    let encrypted = laravel::crypt::encrypt_string(&secret)?;
    laravel::db::query!("UPDATE users SET mfa_secret_encrypted = {encrypted}, mfa_enabled = true WHERE id = {user_id}")
        .update()
        .await?;
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/mfa/challenge");

    for ip in 1..=5 {
        app.post("/mfa/challenge")
            .with_cookies_from(&login)
            .with_ip([203, 0, 113, ip])
            .from("/mfa/challenge")
            .form([("code", "000000")])
            .await
            .assert_redirect_back_with_errors(&["code"]);
    }

    app.post("/mfa/challenge")
        .with_cookies_from(&login)
        .with_ip([198, 51, 100, 20])
        .form([("code", "000000")])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn login_rejects_wrong_passwords(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back()
        .assert_guest();

    let failure = AuditLog::first_where(AuditLog::action.eq("auth.login_failed")).await?;
    assert_eq!(failure.map(|record| record.user_id), Some(None));

    Ok(())
}

#[laravel::test]
async fn repeated_login_attempts_from_one_ip_are_throttled(app: Application) -> laravel::Result<()> {
    for _ in 0..10 {
        app.post("/login")
            .from("/login")
            .with_ip([203, 0, 113, 7])
            .form([("email", "missing@example.com"), ("password", "incorrect")])
            .await
            .assert_redirect_back();
    }

    app.post("/login")
        .from("/login")
        .with_ip([203, 0, 113, 7])
        .form([("email", "missing@example.com"), ("password", "incorrect")])
        .await
        .assert_too_many_requests();

    let failures = AuditLog::query()
        .filter(AuditLog::action.eq("auth.login_failed"))
        .get()
        .await?;
    assert_eq!(failures.len(), 1);

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_from_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn expired_forms_redirect_only_for_inertia(app: Application) {
    app.post("/login")
        .header("sec-fetch-site", "cross-site")
        .header("referer", "/login")
        .header("X-Inertia", "true")
        .await
        .assert_status(303)
        .assert_redirect_to("/login")
        .assert_session_has("status", "The page expired. Please try again.");

    app.post("/login")
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_forbidden()
        .assert_header("x-csrf-error", "token-mismatch");
}
