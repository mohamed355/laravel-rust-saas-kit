# Laravel Rust SaaS Kit

> Build your next SaaS with Rust, without rebuilding the foundations.

A 100% open-source (MIT) SaaS starter kit built natively on [Laravel for Rust](https://laravel.com/rust) — typed models, mandatory MFA, organizations & typed RBAC, Stripe/Asaas billing, queues, durable workflows, and Inertia + React in one Rust framework. **Independent project: no official affiliation, certification, or endorsement by the Laravel team is claimed.**

## Build Profiles (100% MIT Open Source)

| | Minimal build (`--no-default-features`) | Full build (default `pro` feature) |
|---|---|---|
| License | **MIT License** (`LICENSE`) — 100% open source | **MIT License** (`LICENSE`) — 100% open source |
| Includes | Auth foundation, mandatory MFA, dashboard shell, React/Inertia/Tailwind, Projects example, Docker local stack, `saas-kit` CLI | Everything in Minimal + multi-tenancy, organizations, typed RBAC, Stripe/Asaas billing, entitlements, durable workflows, admin, audit, API keys, webhooks, files, AI gateway |

The entire project is **100% open source under the OSI-approved MIT License** — free for personal and commercial use with zero royalties, no revenue restrictions, and no DRM.

## Quick Start

Prerequisites: Rust 1.99+, Node 22/24, Docker.

```bash
# 1. Start local services
docker compose up -d postgres redis minio mailpit

# 2. Configure
cargo run --bin saas-kit -- setup     # creates .env from .env.example
cargo run --bin saas-kit -- doctor    # verifies toolchain, config, DB, Redis, storage

# 3. Migrate and run
cargo run --bin laravel-rust-saas-kit -- migrate
cargo run --bin laravel-rust-saas-kit          # http://127.0.0.1:8000
npm run build                                   # frontend assets (or npm run dev for Vite)
```

Demo: open `/` for the landing page, `/features` for the live capability catalog, `/docs/getting-started` for built-in documentation, and `/projects` (login + TOTP MFA required) for the removable Projects example module. Health endpoints: `/health/live`, `/health/ready`, `/api/health/ready`, and framework `/up`.

![Landing](docs/screenshots/landing.png)

![Dashboard with the guided tour](docs/screenshots/dashboard.png)

![Durable workflow runs](docs/screenshots/workflows.png)

## Install the `saas-kit` CLI

Prebuilt binaries for Linux (x86_64, ARM64), macOS (Intel, Apple Silicon) and Windows (x86_64) are attached to every [GitHub Release](https://github.com/mzet97/laravel-rust-saas-kit/releases).

**Linux / macOS (one command):**

```bash
curl -fsSL https://raw.githubusercontent.com/mzet97/laravel-rust-saas-kit/main/scripts/install.sh | sh
```

The installer detects your OS/architecture, downloads the matching `saas-kit-<version>-<target>.tar.gz`, and installs to `~/.local/bin` (override with `SAAS_KIT_INSTALL_DIR`, pin a version with `SAAS_KIT_VERSION=v0.3.0`).

**Windows:** download `saas-kit-<version>-x86_64-pc-windows-msvc.zip` from the release page, unzip, and add the folder to your `PATH`.

**From crates.io (any platform with Rust):**

```bash
cargo install laravel-rust-saas-kit   # installs `saas-kit` (and the app server binary)
```

**Verify:** `saas-kit doctor` inside your project checks the toolchain, config, database, Redis and storage.

## `saas-kit` CLI

- `saas-kit setup` — create `.env` from `.env.example` when missing.
- `saas-kit doctor` — check dependencies, versions, config, database, Redis, and storage; exits non-zero with actionable fixes.
- `saas-kit make:module <Name>` — generate model + handler + SDD spec + test (explicit wiring steps printed; the build never breaks silently).
- `new`, `make:crud`, `make:workflow`, `make:integration`, `upgrade` are specified requirements gated on verified framework capabilities and report their status honestly until implemented.

## Architecture, Security & Performance Highlights

Modular monolith with a single Rust codebase (`edition = "2024"`, `mimalloc` allocator, thin-LTO stripped release binary) and PostgreSQL database (30 forward-only migrations). Boundaries: SaaS Core / Minimal (`--no-default-features`) / Full (`pro`, default) / Customer modules / Example modules (`Projects`) / Framework adapters. Minimal builds upgrade seamlessly to Full via forward migrations that atomically create an initial tenant and backfill ownership.

### Security & Transactional Guarantees (CI-verified)
- **Mandatory TOTP MFA**: encrypted TOTP secrets, atomic replay-resistant step counter, hashed one-time recovery codes with one-click copy UI, per-IP and per-account throttling, `session.regenerate()` after verification, `SESSION_ENCRYPT=true` in production, and `Cache-Control: no-store, private` on secret-bearing & authenticated web responses.
- **Strict Multi-Tenancy & Typed RBAC (`Role`/`Permission`)**: web writes resolve the active session organization fail-closed (`403` on revoked membership, no silent fallback); scoped `ApiKey`s are strictly bound to their `organization_id` across every resource, `/v1/organizations/{org}/...` route, and `/v1/search`; typed RBAC is enforced on reads, exports, billing, API keys, webhooks, and **before** API usage metering; cross-tenant resources return `404`.
- **Transactional & Concurrency Integrity**: `db::transaction_with_attempts(3)` + `lock_for_update()` + `ON CONFLICT DO NOTHING` for usage metering (`usage_counters` cold-start burst safety + `checked_add`), initial organization provisioning/backfill, project & storage quotas (SQL `SUM(size_bytes)` + orphan storage cleanup), atomic Stripe webhook deduplication & retry (`processed_at IS NULL` reprocessed, `metadata[plan_slug]` reconciled), member role changes/ownership transfer, and invitation acceptance.
- **Outbound SSRF, CORS & Edge Hygiene**: HTTPS-only outbound webhooks with DNS-pinned private/loopback/link-local/ULA rejection and disabled redirects; `APP_KEY`-encrypted webhook secrets and BYOK AI keys; configurable `CORS_ALLOWED_ORIGINS` (defaults to `APP_URL` in production, 600s preflight cache), `TRUSTED_PROXIES`, optional `TRUSTED_HOSTS`, HSTS in production, and non-privileged prod-guarded demo seeder.

### Performance & Usability
- **Concurrent DB Queries**: `tokio::try_join!` parallelizes dashboard checklist counts, admin overview/metrics aggregates (SQL `GROUP BY`), billing page usage lookups, and multi-entity search.
- **Cloud-Native Packaging**: multi-stage `Dockerfile` with BuildKit cargo caches, Chainguard distroless non-root runtime (`UID 65532`, zero High/Critical CVEs), Cosign keyless image signing & CycloneDX SBOM attestations, and Cloud Run `--cpu-boost` with same-region Artifact Registry pulls (`us-central1`).
- **Polished Inertia + React UI**: high-contrast dark app shell, role-aware navigation (Platform Admin hidden for non-admins), active organization & role indicator, `⌘K` / `Ctrl+K` Command Palette with abortable debounced search, one-click Copy for one-time secrets & MFA codes, and loading/flash feedback across forms.

## Production Deployment (Google Cloud Run + Cloudflare DNS)

Automated production deployment lives in [`.github/workflows/deploy-google-cloud.yml`](.github/workflows/deploy-google-cloud.yml) (OIDC Workload Identity Federation, zero static JSON keys, security gates + Trivy + Cosign + migration job + immutable digest deploy + security-header smoke tests).

- Full GCP Cloud Run & Cloudflare custom-domain runbook (PT-BR): [docs/deployment/guia-google-cloud.md](docs/deployment/guia-google-cloud.md)
- Custom domains work without extra Load Balancer cost via **Cloud Run Domain Mapping** + **Cloudflare Proxy (SSL/TLS Full Strict)** and GitHub Actions variables `APP_URL`, `CORS_ALLOWED_ORIGINS`, and optional `TRUSTED_HOSTS`.

See [docs/architecture/framework-capability-matrix.md](docs/architecture/framework-capability-matrix.md), [docs/architecture/data-model.md](docs/architecture/data-model.md), [docs/security/threat-model.md](docs/security/threat-model.md), [docs/security/audit-2026-12.md](docs/security/audit-2026-12.md), [PROJECT_STATUS.md](PROJECT_STATUS.md), and [ROADMAP.md](ROADMAP.md).

## Development & Verification

### Compose the kit in another application

With the kit as a Cargo dependency, register its provider on the host's application builder. The host registers the session guard. Boot fails if the kit user guard is missing:

```rust
use app::{SaaSKitProvider, configure_auth};
use laravel::Application;

let builder = Application::configure()
    .with_providers(|providers| {
        providers.add(SaaSKitProvider);
    })
    .with_auth(|auth, _| configure_auth(auth));
```

The provider registers the kit's normal routes, migrations, Inertia middleware and MFA. Add host-specific routes and migrations through another provider. Keep the kit dependency's `app` library name for framework discovery and give the host library a distinct name. Reserve the kit route paths and migration names. Run the host's `migrate` command once per deployment. Use the usual `app::configure()` entry point for the standalone profile. The host must copy and build the Inertia root template and React pages. Cargo updates do not deliver UI fixes.

**Discovery:** Only the crate named `app` is discovered automatically. In the host provider call `config.discover(env!("CARGO_CRATE_NAME"), env)` in `config` and `app.discover(env!("CARGO_CRATE_NAME"))` in `register` for services, listeners, commands and schedules. Register other host features such as flags explicitly. See the [example host](tests/fixtures/consumer/src/lib.rs) and [ADR-015](docs/decisions/adr-015-host-discovery.md).

**Proxies:** The package only configures trusted proxies when `TRUSTED_PROXIES` is set. Limit it to trusted addresses. The standalone entry point retains the Cloud Run default.

### Run verification locally

```bash
# Rust format, lint & test (Full + Minimal builds)
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo clippy --no-default-features --all-targets --locked -- -D warnings
cargo test --locked
cargo test --no-default-features --locked

# Policy, documentation & security checks
sh scripts/check-licensing.sh
sh scripts/check-docs.sh
python3 scripts/check-security-exceptions.py
sh tests/release_tag.sh

# Frontend & E2E
npm run types:check && npm run check && npm run build
npx playwright test e2e/smoke.spec.ts
```

Spec-Driven Development: [.specify/memory/constitution.md](.specify/memory/constitution.md) governs; specs in `specs/` and ADRs in [docs/decisions/README.md](docs/decisions/README.md).

## License

100% Open Source under the **MIT License** — see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Free for personal and commercial use, with zero royalties and no DRM.
