use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::Redirect;
use laravel::{Application, inertia, model};

use crate::http::middleware::{
    HandleInertiaRequests, require_active_account, require_legal_acceptance, require_mfa, security_headers,
};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn kit_migrations = "database/migrations");

/// Configure.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(kit_migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_errors(|errors, _| {
            errors.render(|_: &TokenMismatch, request, _| {
                request.header("X-Inertia").map(|_| {
                    Redirect::back()
                        .status(303)
                        .with("status", "The page expired. Please try again.")
                })
            });
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // Restrict trusted proxies via `TRUSTED_PROXIES` (comma-separated IPs/CIDRs
            // or `"*"` for dynamic TLS-terminating platforms such as Cloud Run).
            let proxies: Vec<String> = std::env::var("TRUSTED_PROXIES")
                .unwrap_or_else(|_| "*".to_string())
                .split(',')
                .map(|entry| entry.trim().to_string())
                .filter(|entry| !entry.is_empty())
                .collect();
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }
            // Optional comma-separated list of allowed Host headers (e.g. during
            // custom-domain cutover when serving both a Cloudflare domain and a
            // Cloud Run URL). When unset, the framework enforces `APP_URL`'s host
            // automatically in production.
            if let Ok(raw_hosts) = std::env::var("TRUSTED_HOSTS") {
                let hosts: Vec<String> = raw_hosts
                    .split(',')
                    .map(|entry| entry.trim().to_string())
                    .filter(|entry| !entry.is_empty())
                    .collect();
                if !hosts.is_empty() {
                    middleware.trust_hosts(hosts);
                }
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(security_headers)
                    .append(require_mfa)
                    .append(require_legal_acceptance)
                    .append(require_active_account);
            });
        })
}

/// Create.
pub fn create() -> Application {
    configure().create()
}
