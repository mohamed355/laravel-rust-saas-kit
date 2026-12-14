use laravel::auth::AuthConfig;
use laravel::container::{Container, Registrar};
use laravel::foundation::{ApplicationBuilder, ServiceProvider};
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::Redirect;
use laravel::{Application, inertia, model};

use crate::http::middleware::{
    HandleInertiaRequests, require_active_account, require_legal_acceptance, require_mfa, security_headers,
};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn kit_migrations = "database/migrations");

/// Registers the kit's routes, migrations and web middleware.
pub struct SaaSKitProvider;

impl ServiceProvider for SaaSKitProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(kit_migrations());
        app.errors().render(|_: &TokenMismatch, request, _| {
            request.header("X-Inertia").map(|_| {
                Redirect::back()
                    .status(303)
                    .with("status", "The page expired. Please try again.")
            })
        });
        app.routing()
            .web(routes::web::routes)
            .api(routes::api::routes)
            .channels(routes::channels::routes)
            .health("/up");

        let middleware = app.middleware();
        // Restrict trusted proxies via `TRUSTED_PROXIES` (comma-separated IPs/CIDRs
        // or `"*"` for dynamic TLS-terminating platforms such as Cloud Run).
        let proxies: Vec<String> = std::env::var("TRUSTED_PROXIES")
            .unwrap_or_default()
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
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let registry = app.resolve::<laravel_http::auth::Registry>().await?;
        registry.definition::<User>().map_err(|_| {
            laravel::abort_with(
                500,
                "SaaSKitProvider requires .with_auth(|auth, _| configure_auth(auth))",
            )
        })?;
        Ok(())
    }
}

/// Registers the kit user model as the host's session guard.
pub fn configure_auth(auth: &mut AuthConfig) {
    auth.session::<model::Users<User>>();
}

/// Configures the standalone kit application.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(SaaSKitProvider);
        })
        .with_middleware(|middleware, _| {
            // The standalone Cloud Run deployment terminates TLS at the proxy.
            if std::env::var_os("TRUSTED_PROXIES").is_none() {
                middleware.trust_proxies(["*"]);
            }
        })
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| configure_auth(auth))
}

/// Creates the standalone kit application.
pub fn create() -> Application {
    configure().create()
}
