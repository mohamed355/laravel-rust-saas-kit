# Changelog

All notable changes are documented here (Keep a Changelog format). Versions follow the kit's release policy; upgrade guides accompany breaking changes.

## [Unreleased]

### Added
- Register the kit's routes, migrations and web middleware with `SaaSKitProvider`, and its session guard with `configure_auth`, so the kit can be a Cargo dependency of another application. The application keeps registering the guard and fails to boot without it, package consumers opt into trusted proxies explicitly, and they supply their own UI assets. The kit keeps the `app` library name, which Laravel for Rust discovers on its own, so a consuming application must use another library name (ADR-016).

### Changed
- Upgrade Laravel Rust to 0.3.0. Migration names and schema operations are preserved, and PostgreSQL records migrations by filename, so the transaction signature changes do not replay applied migrations. Migration `000030` replaces the single-column `jobs.queue` index with `(queue, id)`, the index Laravel Rust 0.3.0 creates on fresh installs.
- Expired Inertia forms redirect back with a status message. Other CSRF mismatches return 403 with the token-mismatch header. Fallback routes handle GET and HEAD. API errors use JSON for 404 and 405.
- PostgreSQL now uses tokio-postgres and rustls. Verify TLS on each staging target and compare the default 75-second server idle timeout with the upstream proxy timeout before rollout.
- Flashed status messages ("Profile updated.", "The page expired. Please try again.", a newly created API key or webhook secret) now show in a notice at the top of the app shell, with a copy button when the message carries a secret. Before, only the billing, API key, webhook and privacy pages rendered them, so every other page reloaded without a message.

## [0.3.0] - 2026-12-13

### Added
- **Data protection & privacy (SPEC-031, technical controls for LGPD and GDPR; not a compliance certification):**
  - Legal transparency: versioned Terms and Privacy Policy on `/legal/{document}`, acceptance recorded at registration, and a blocking re-acceptance page when a document changes (migration `000025`).
  - Privacy Center on `/profile/privacy`: a JSON data export with daily pruning of expired files (migration `000026`), account deletion with a grace period, cancellation and account restriction in between (migration `000027`), and an e-mail change confirmed through a time-limited link (migration `000028`).
  - Account erasure: sessions and credentials are revoked when the request is made. Organizations the user owns alone are deleted, resources the user created inside a surviving organization move to its owner, and an organization shared with members blocks the request until ownership is transferred.
  - Transactional e-mails and status notices for the export, the deletion request and the e-mail change in `en-US`, `pt-BR` and `es-ES`.
  - Consent registry: every grant and withdrawal appends a decision with its purpose, source, privacy policy version and evidence, and a signed-in user changes each purpose from the privacy page (migration `000029`).
  - The data export holds the user's own rows, and the rows of an organization only while the user is a member of it.
  - Cookie consent, off by default (`COOKIE_CONSENT_ENABLED`): a banner stores the visitor's categories in an encrypted cookie for six months, and `<ConsentScript>` loads a third-party script only after consent.
  - Operator commands `privacy:export` and `privacy:erase` serve a data-subject request that arrives by e-mail: they find the user by address, refuse what the privacy page refuses, ask for a confirmation before erasing, and write an audit entry.
  - Data map in `docs/architecture/privacy-data-map.md`: every table's data, purpose, suggested legal basis, retention and fate at export and erasure. `tests/privacy_data_map.rs` fails when a table that names a user is not classified. ADR-015 records why the audit trail outlives an erased account.
  - A `Privacy & Data Protection` topic in the documentation and a `Data Protection` entry in the capability catalog (32 capabilities).

### Changed
- `mail`, `workflows` and `support::i18n` are part of the Community build (`--no-default-features`), because account erasure needs them.
- The app shell hides its navigation while a deletion request is pending, and the login page shows status notices.
- The data export carries the consent history, and account erasure removes it.
- Failed jobs are flushed daily after `FAILED_JOBS_RETENTION_DAYS`, and a visitor's consent decisions are deleted after `CONSENT_RECORD_RETENTION_DAYS` (365).
- The invitation job carries the invitation's id instead of the invitee's e-mail address and reads it when the job runs, so a failed job kept for inspection does not hold the address. It skips an invitation that was accepted, withdrawn or expired meanwhile.
- The data export carries the rollout flags in effect for the user, and account erasure forgets the flags stored for them.
- Dependencies and GitHub Actions kept current by Dependabot: `@inertiajs/react` and `@inertiajs/vite` 3.11.0, `vite-plus` 1.9.0 (with the Vite alias on 8.4.0), the Chainguard runtime image digest, and the `setup-node`, `rust-toolchain` and `setup-uv` actions.

### Fixed
- Deleting an organization, or erasing an account that owns one alone, now deletes the stored files with their blobs. Only the rows went before, and the blobs stayed on the disk.
- A debug build needs a little more stack for a request than the 2 MiB that threads get by default (about 100 KB for each middleware layer, about 900 KB more to start a workflow), which stopped `tests/auth.rs` on CI. `.cargo/config.toml` now sets `RUST_MIN_STACK` to 8 MiB for `cargo test` and `cargo run`, so the development server and the queue worker of `npm run dev` get the same room. A `RUST_MIN_STACK` you export yourself still wins.
- The language selector on the landing page translated two strings only. The landing page, the auth pages, the profile, the dashboard, the projects and organizations pages and the app shell are now localized in `en-US`, `pt-BR` and `es-ES`, and a signed-in user's choice is saved through `POST /profile/locale`.
- The release workflow builds the Windows `saas-kit` binary, uploads every CLI archive, and falls back to `CARGO_REGISTRY_TOKEN` when crates.io Trusted Publishing is not configured.

### Security
- Require `serde_json 1.0.157` (fixes RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659) and refresh four yanked lockfile entries (`ecdsa 0.17.1`; `serde`, `serde_core` and `serde_derive` 1.0.230`).

## [0.2.0] - 2026-12-07

### Changed
- **Principal Security, Concurrency, Performance & Deploy Hardening (2026-12-06):**
  - **API Key Org-Binding & RBAC (`KIT-REV-08`, `KIT-REV-09`):** Added `TenantContext::for_api_organization` and `TenantContext::api_key_organization_id` enforcing strict `ApiKey::organization_id` scoping on `/v1/organizations/{org}/{invitations,members,transfer-ownership,deletion,export}` and `/v1/search`. Enforced `ApiManage`, `WebhooksManage`, `BillingRead`, and `OrganizationManage` (+ audit logging) on sensitive read/export routes; moved `ProjectsWrite` check ahead of `metering::consume` in `projects::api_store`; validated `expires_in_days` in `1..=3650`.
  - **Edge, Cache & Transport Security (`KIT-REV-10`):** Added `Cache-Control: no-store, private` to secret-issuing API endpoints (`api_keys::store`, `webhooks::store`, `invitations::store`), MFA setup/recovery pages, and non-public web routes; added production HSTS (`max-age=31536000; includeSubDomains`); made CORS configurable via `CORS_ALLOWED_ORIGINS` (defaulting to `APP_URL` in production, 600s preflight cache); added optional `TRUSTED_HOSTS` env support in `src/app.rs`.
  - **Concurrency & Atomicity (`KIT-REV-11`):** Hardened `actions::metering::consume` with `INSERT ... ON CONFLICT DO NOTHING` + `SELECT ... FOR UPDATE` + `checked_add` + positive amount validation; wrapped `actions::tenancy::ensure_initial_organization` in a boxed transaction with `ON CONFLICT DO NOTHING` and single-SQL project backfill.
  - **Performance & Frontend Usability (`KIT-REV-12`):** Enabled `[profile.release]` (`lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`); parallelized queries with `tokio::try_join!` in `admin::{overview,metrics}`, `billing::page` (removing duplicate subscription query), and `search::run_search`; shared lean `auth` / `active_tenant` props in `HandleInertiaRequests`; fixed dark-theme contrast in `AppLayout` & `CommandPalette`, hid `Platform Admin` for non-admins, added active org badge, `⌘K` trigger, `AbortController`/loading state in search, one-click Copy buttons for API keys/webhooks/MFA codes, and flash status banner in `Billing/Index`.
  - **GCP Cloud Run Deploy & Cloudflare DNS Runbook:** Restored same-region Artifact Registry default (`us-central1`), hardened the Cloud Run migrations job (`update` parity + `/usr/local/bin/app`), added `vars.APP_URL`/`TRUSTED_HOSTS`/`CORS_ALLOWED_ORIGINS` with `^;^` delimiter escaping, `--cpu-boost`, `SESSION_ENCRYPT=true`, BuildKit cargo caches in `Dockerfile`, security-header smoke tests, and step-by-step Cloudflare custom-domain setup in `docs/deployment/guia-google-cloud.md`. Expanded `tests/review_hardening.rs` to 14 tests (**126 Full / 30 Minimal** passing).
- **License (ADR-014, PR `#26`):** Migrated the entire repository to the standard OSI-approved **MIT License** (`LICENSE`, `Cargo.toml`, `package.json`, `THIRD_PARTY_NOTICES.md`). Removed all fair-code / 1% revenue donation clauses, Gumroad configuration (`GUMROAD_PRODUCT_URL`), and legacy license files (`COMMERCIAL-LICENSE-FAQ.md`, `LICENSE-COMMUNITY`, `LICENSE-PRO-DRAFT`, `docs/commercial/gumroad-product.md`). Retained Cargo's `pro` feature strictly as a technical composition switch (`--no-default-features` minimal build vs default full build, both 100% MIT).
- **Security & Multi-Tenancy Hardening (PR `#26`):**
  - Hardened `database/seeders/mod.rs`: `demo@example.com` never receives `is_platform_admin = true`, guarded by `APP_ENV != production || DEMO_MODE=true`, and idempotent on re-runs.
  - Added fail-closed `TenantContext::from_session_for_write` (403 on revoked membership, no silent fallback) and `TenantContext::for_api_request` (strict `ApiKey::organization_id` binding) across `projects`, `files`, `api_keys`, `webhooks`, `billing`, `ai`, and `search` (plus dedicated `search::web_search`).
  - Added typed `Role` / `Permission` RBAC module (`src/support/authorization.rs`), closed demoted-viewer deletion bypass in `projects::destroy`, enforced `Permission::BillingManage` and `FakePaymentProvider::ensure_allowed` on web billing routes, and added `Cache-Control: no-store` + audit logging on secret-issuing web routes.
  - Wrapped Stripe webhook deduplication/sync in `db::transaction_with_attempts(3)` + `lock_for_update()` so unprocessed rows (`processed_at IS NULL`) safely retry, and propagated/reconciled `metadata[plan_slug]` across Checkout and webhooks.
  - Serialized `projects::store`, `files::{api_store,web_store}` (SQL `SUM(size_bytes)` + orphan storage cleanup + path-traversal filename validation), `members::{change_role,remove,transfer_ownership}`, and `invitations::accept` (returning persisted membership role for existing members) inside transactions with row locks.
  - Made `TRUSTED_PROXIES` configurable via env, removed no-op `example_middleware`, preserved custom `Referrer-Policy`/security headers, added `session.regenerate()` after MFA completion, preserved encrypted BYOK AI keys on partial config updates (`clear_api_key: true` to clear), parallelized `dashboard::show` checklist counts with `tokio::try_join!`, aggregated `admin::metrics` via SQL `GROUP BY`, and aligned `Dockerfile` storage ownership (`--chown=65532:65532`) with `USER 65532:65532`.

### Added
- Security hardening (PR `#24`): mandatory TOTP MFA (encrypted secrets, atomic replay counter, hashed one-time recovery codes, per-IP/account throttles), DNS-pinned HTTPS-only outbound webhooks with redirects disabled, `APP_KEY`-encrypted webhook signing secrets (migration `000022`), SHA-256 minimized incoming Stripe webhook storage (migration `000023`), mandatory MFA schema (migration `000024`), Chainguard distroless runtime image, keyless Cosign image signing, CycloneDX SBOMs, and automated security workflow (`Gitleaks`, `cargo-audit`, `cargo-deny`, `OSV-Scanner`, `npm audit`, `Semgrep`, `Trivy`, `actionlint`, `zizmor`).
- Regression suite `tests/review_hardening.rs` (8 tests) bringing total coverage to **120 Full / 30 Minimal Rust tests** across 37 suites + 3 Playwright E2E smoke specs.
- Identity: native e-mail verification (signed links, notice/resend), anti-enumeration password reset, profile and password change.
- Multi-tenancy: organizations, hashed expiring invitations, member management with last-owner invariant and ownership transfer, session organization switching.
- Billing domain: persisted subscriptions with an explicit state machine, per-plan entitlements and atomic, idempotent per-tenant usage metering; Stripe Checkout/Portal/Webhooks and optional Asaas Pix behind the provider boundary.
- Durable workflows: onboarding, trial lifecycle, data export and organization deletion (7-day grace), all on the native engine.
- Queues: scheduled invitation pruning, audit pruning, and orphan-file cleanup jobs with retry policies; failed-job inspection for platform admins.
- Storage: private tenant files with signed 5-minute downloads and plan byte limits; audit trail and platform admin with per-user feature-flag management.
- Public API: revocable scoped API keys, signed outgoing webhooks (SSRF-validated), tenant-filtered search, in-app notifications, optional AI gateway with pre-call token metering.
- Realtime: private organization/user channels authorized by membership and MFA verification.
- Capability showcase (`/features`, `/api/capabilities`) and Next.js-style docs system (`/docs/{slug}`) generated from one honest catalog.
- Observability: OpenTelemetry feature enabled; deep readiness on stateless routes degrading to 503 JSON when the database is down.
- SDD foundation: 30 specs with plans/tasks/acceptance/verification, 14 ADRs, formal data model, OpenAPI contract, structural audit script.
- Official Laravel Rust `0.1.4` skeleton foundation (Laravel CLI `0.3.0`) renamed to `laravel-rust-saas-kit`, `saas-kit` CLI (`setup`, `doctor`, `make:module`), Docker Compose local stack, and Google Cloud Run deployment guide & workflow.
