# ADR-016: Keep the kit's `app` library name

**Status.** Accepted (PR #45, 2026-12-14).

**Context.** Laravel for Rust registers configuration sections, services, listeners, commands, scheduled tasks, authentication pages, seeders and feature flags by crate name, and it registers the crate named `app` on its own. The kit's library carries that name, so a standalone checkout gets every `#[derive(Section)]`, `#[singleton]`, `#[command]`, `#[laravel::auth::page]`, `#[seeder]` and `#[flag]` in the kit without a call. Laravel for Rust also supports composing a crate into another application through a service provider, and only an application registers authentication guards, through `with_auth`.

**Decision.** Keep the library name `app`. The kit ships `SaaSKitProvider`, which registers its migrations, routes, error renderers, trusted proxies and hosts, and web middleware, and `configure_auth`, which registers the kit user model as the session guard. A consuming application adds the provider, calls `configure_auth` from its own `with_auth`, and gives its own library another name. The provider's boot check stops the application when the kit user guard is missing. The standalone `app::configure()` keeps the Cloud Run proxy default and the schema dump, and adds the same provider.

**Alternatives.**

- Rename the library to `saas_kit`, so the consuming application can keep the `app` name. Every existing `app::` import would change, and the provider would have to list each kit subsystem that discovery covers today: a new `#[command]` or `#[flag]` would then not register in a host until someone adds it to that list.
- Embed the Inertia root template and the built assets with `laravel::embed!`, so the kit's pages render without copying `resources/js`. Deferred: the release would have to ship the Vite build inside the crate, and an application that changes the pages would still keep its own copy.

**Consequences.** A consuming application cannot name its own library `app`. It discovers its own crate with `config.discover`, `app.discover`, `auth.discover` and `seeders.discover`, and inherits the kit's registrations, including the demo accounts that `db:seed` creates outside production. A kit update changes server behavior through Cargo, but UI changes still need a copy of `resources/js` and `resources/views`. `SaaSKitProvider` reaches the session guard registry through a direct dependency on `laravel-rust-http`, because the `laravel-rust` facade does not re-export that type. The host tests in [tests/fixtures/consumer](../../tests/fixtures/consumer) run in the Rust CI job; the upgrade scripts in the same directory stay a local check, because they need a second checkout and a disposable database.
