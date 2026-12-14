use laravel::prelude::*;

use laravel::auth::RedirectIfAuthenticated;
use laravel::http::middleware::Throttle;

use crate::http::handlers::mfa;
use crate::http::handlers::{
    account_deletion, auth, consents, cookie_consents, dashboard, data_exports, email_changes, health, legal,
    passwords, privacy, profile, projects, showcase, verification, welcome,
};
#[cfg(feature = "pro")]
use crate::http::handlers::{
    admin, ai, api_keys, billing, files, invitations, notifications, organizations, search, webhooks, workflows,
};
use crate::http::middleware::throttle_mfa;

/// Routes.
pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/features", showcase::features_page);
    route.get("/docs", showcase::docs_index);
    route.get("/docs/{slug}", showcase::docs_show);
    route.get("/health/live", health::live);
    route.get("/health/ready", health::ready);
    route.get("/login", auth::show_login);
    route
        .post("/login", auth::login)
        .middleware(Throttle::per_minute(10).bucket("auth-login"));
    route.get("/mfa/setup", mfa::setup);
    route
        .post("/mfa/setup", mfa::store)
        .middleware((Throttle::per_minute(5).bucket("mfa-setup"), throttle_mfa));
    route.get("/mfa/challenge", mfa::challenge);
    route
        .post("/mfa/challenge", mfa::verify)
        .middleware((Throttle::per_minute(5).bucket("mfa-challenge"), throttle_mfa));
    route.get("/register", auth::show_register);
    route
        .post("/register", auth::register)
        .middleware(Throttle::per_minute(5).bucket("auth-register"));
    route.post("/logout", auth::logout);
    route.get("/legal/accept", legal::edit);
    route.post("/legal/accept", legal::update);
    route.get("/legal/{document}", legal::show);
    route
        .post("/cookie-consent", cookie_consents::store)
        .middleware(Throttle::per_minute(10).bucket("cookie-consent"));
    route.delete("/cookie-consent", cookie_consents::destroy);
    route.get("/verify-email", verification::notice);
    route
        .post("/verify-email", verification::resend)
        .middleware(Throttle::per_minute(6).bucket("verification-resend"));
    route.get("/verify-email/{id}/{hash}", verification::verify);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/forgot-password", passwords::show_forgot_password);
        route
            .post("/forgot-password", passwords::send_reset_link)
            .middleware(Throttle::per_minute(6).bucket("password-reset-request"));
        route.get("/reset-password/{token}", passwords::show_reset_password);
        route
            .post("/reset-password", passwords::reset_password)
            .middleware(Throttle::per_minute(10).bucket("password-reset-submit"));
    });
    route.get("/dashboard", dashboard::show);
    route.get("/profile", profile::show);
    route.post("/profile", profile::update);
    route.post("/profile/password", profile::update_password);
    route.post("/profile/locale", profile::web_update_locale);
    route
        .get("/email/confirm/{user}/{token}", email_changes::confirm)
        .middleware(Throttle::per_minute(10).bucket("email-change-confirm"));
    route.get("/profile/privacy", privacy::show);
    route
        .post("/profile/privacy/account", account_deletion::store)
        .middleware(Throttle::per_minute(5).bucket("account-deletion"));
    route.delete("/profile/privacy/account", account_deletion::destroy);
    route.put("/profile/privacy/consents/{purpose}", consents::update);
    route.delete("/profile/privacy/consents/{purpose}", consents::destroy);
    route
        .post("/profile/privacy/exports", data_exports::store)
        .middleware(Throttle::per_minute(3).bucket("data-exports"));
    route.get("/profile/privacy/exports/{data_export}", data_exports::show);
    route.delete("/profile/privacy/exports/{data_export}", data_exports::destroy);
    route
        .post("/profile/privacy/email", email_changes::store)
        .middleware(Throttle::per_minute(5).bucket("email-change"));
    route.get("/projects", projects::index);
    route.post("/projects", projects::store);
    route.delete("/projects/{project}", projects::destroy);

    #[cfg(feature = "pro")]
    {
        route.get("/billing", billing::page);
        route.post("/billing/subscribe", billing::web_subscribe);
        route.post("/billing/cancel", billing::web_cancel);
        route.get("/files", files::web_page);
        route.post("/files", files::web_store);
        route.get("/files/{stored_file}/download", files::web_download);
        route.delete("/files/{stored_file}", files::web_destroy);
        route.get("/notifications", notifications::web_page);
        route.post("/notifications/{app_notification}/read", notifications::web_mark_read);
        route.get("/settings/api-keys", api_keys::web_page);
        route.post("/settings/api-keys", api_keys::web_store);
        route.delete("/settings/api-keys/{api_key}", api_keys::web_destroy);
        route.get("/workflows", workflows::index);
        route.get("/search", search::web_search);
        route.get("/settings/webhooks", webhooks::web_page);
        route.post("/settings/webhooks", webhooks::web_store);
        route.delete("/settings/webhooks/{webhook_endpoint}", webhooks::web_destroy);
    }

    #[cfg(feature = "pro")]
    {
        route.get("/ai", ai::playground);
        route.post("/ai", ai::playground_chat);
        route.get("/organizations", organizations::index);
        route.post("/organizations", organizations::store);
        route.post("/organizations/{organization}/switch", organizations::switch);
        route.post("/invitations/{token}/accept", invitations::accept);
        route.get("/admin", admin::overview);
        route.get("/admin/audit", admin::audit);
    }

    route.fallback(async || laravel::abort(404));
}
