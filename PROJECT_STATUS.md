# Project Status

- **Updated:** 2026-12-14
- **License:** 100% Open Source — OSI-approved **MIT License** ([ADR-014](docs/decisions/adr-014-mit-open-source-license.md), PR `#26`)
- **Framework:** Laravel CLI `0.3.0`, `laravel-rust 0.3.0`, Rust `1.99+` (edition 2024, `mimalloc`, thin-LTO/stripped release), Node `24.x`, PostgreSQL `17`/`18`
- **Build profiles:** Full (`default = ["pro"]`) and Minimal (`--no-default-features`) — both 100% MIT and CI-verified on every PR/push.

## Shipped & Verified Milestones

- **SDD & Architecture:** 31 specs in `specs/`, 4 templates, 16 ADRs (`docs/decisions/README.md`), formal data model (`docs/architecture/data-model.md`), OpenAPI contract, and 100% traceability matrix (`scripts/check-sdd.sh` passes).
- **Auth & Mandatory MFA (`SPEC-003`, PR `#24` + 2026-12-06 hardening):** registration, login, e-mail verification (signed links), anti-enumeration password reset, profile/password management, mandatory TOTP enrollment & challenge with one-click copy UI, encrypted TOTP secrets, atomic replay counter, hashed one-time recovery codes, per-IP/account throttles, `session.regenerate()` after MFA completion, `SESSION_ENCRYPT=true` in production, and `Cache-Control: no-store, private` on authenticated/secret responses.
- **Multi-Tenancy, Organizations & Typed RBAC (`SPEC-004`–`006`, PR `#26` + 2026-12-06 hardening):** organizations, atomic concurrency-safe `ensure_initial_organization` backfill, hashed expiring invitations (transactional `accept` returning persisted membership role), member management with transactional last-owner invariant and atomic ownership transfer, session organization switching with fail-closed writes (`TenantContext::from_session_for_write`), scoped API keys bound strictly to `organization_id` across every endpoint including `/v1/organizations/{org}/...` and `/v1/search`, and typed `Role`/`Permission` authorization (`src/support/authorization.rs`) enforced across reads, exports, billing, API keys, webhooks, and before API metering.
- **Billing, Plans & Metering (`SPEC-007`–`009`, PR `#26` + 2026-12-06 hardening):** persisted subscriptions with explicit state machine, Stripe hosted Checkout + Customer Portal + atomic transactional webhook deduplication/retry (`processed_at IS NULL` reprocessed, `metadata[plan_slug]` reconciled), Asaas Pix adapter (Brazil), per-plan entitlements, cold-burst-safe atomic idempotent metering (`INSERT ... ON CONFLICT DO NOTHING` + `SELECT ... FOR UPDATE` + `checked_add`), and RBAC + production fake-provider guard on both API and web routes.
- **Workflows, Queues, Storage, API, Webhooks, Notifications, Search, AI, Admin (`SPEC-010`–`023`):** durable onboarding/trial/export/deletion workflows, scheduled pruning jobs, private tenant files with SQL-aggregated byte quota enforcement + orphan cleanup + path validation, HTTPS-only DNS-pinned SSRF-safe webhooks with `APP_KEY`-encrypted secrets, concurrent (`tokio::try_join!`) tenant-filtered web & API search / dashboard / billing / admin metrics, in-app notifications, BYOK AI gateway, and high-contrast dark Inertia/React UI with role-aware navigation & `⌘K` Command Palette.
- **Security, Packaging & Cloud Run (`SPEC-025`–`030`, 2026-12-06 hardening):** `TRUSTED_PROXIES`, optional `TRUSTED_HOSTS`, env-configurable `CORS_ALLOWED_ORIGINS` (defaulting to `APP_URL` in production), HSTS in production, non-overwriting security headers, non-privileged prod-guarded demo seeder (`is_platform_admin: false`), BuildKit-cached zero-high/critical CVE Chainguard runtime image (`USER 65532:65532`), same-region Artifact Registry (`us-central1`) + `--cpu-boost` + custom-domain `vars.APP_URL` Cloud Run CD + Cloudflare DNS runbook, keyless Cosign image signing & SBOM attestations, backup/restore drill, chaos drills, and k6 benchmarks.
- **Data Protection (`SPEC-031`, PR `#49`):** versioned Terms and Privacy Policy with acceptance recorded at registration and a blocking re-acceptance page when a document changes, a privacy center with a JSON data export and daily pruning of expired files, account deletion with a grace period, cancellation and account restriction in between, account erasure that hands the resources a user created inside a surviving organization to its owner, an e-mail change confirmed through a time-limited link, a consent registry with an optional cookie banner, operator commands `privacy:export` and `privacy:erase`, and a data map enforced by `tests/privacy_data_map.rs` (technical controls for LGPD and GDPR, not a compliance certification).
- **Package Composition (`SPEC-028` FR-004, PR `#45`):** `SaaSKitProvider` registers the kit's routes, migrations and web middleware in another application and `configure_auth` its session guard. The kit keeps the `app` library name, which Laravel for Rust discovers on its own ([ADR-016](docs/decisions/adr-016-host-discovery.md)); the consuming application copies and builds the React pages. Verified by `tests/fixtures/consumer` in the Rust CI job.
- **MIT 100% Open Source Migration (`ADR-014`, PR `#26`):** standard OSI-approved MIT License across `LICENSE`, `Cargo.toml`, `package.json`, `README.md`, landing/features/docs, `release.yml`, and `scripts/check-licensing.sh`.

## Latest Verified Test & CI Results (2026-12-13, `main` at `d7c2540`, CI run 49045083718)

| Gate | Command / Workflow | Result |
|---|---|---|
| Rust format | `cargo fmt --check` | Pass |
| Rust lint (Full & Minimal) | `cargo clippy --all-targets --locked -- -D warnings` (both profiles) | 0 errors |
| Rust tests (Full) | `cargo test --locked` | **181 passed, 0 failed** (44 suites, incl. 14 tests in `tests/review_hardening.rs`) |
| Rust tests (Minimal) | `cargo test --no-default-features --locked` | **72 passed, 0 failed** (44 suites) |
| Migrations | 30 forward-only migrations (`000000`–`000029`) on fresh PostgreSQL | **30/30 applied cleanly** |
| Licensing audit | `sh scripts/check-licensing.sh` | Pass (100% MIT) |
| Rustdoc audit | `sh scripts/check-docs.sh` | Pass (100% documented in both profiles) |
| SDD & security gates | `sh scripts/check-sdd.sh`, `python3 scripts/check-security-exceptions.py`, `sh tests/release_tag.sh` | Pass |
| Frontend | `npm run types:check && npm run check && npm run build` | Pass |
| Playwright E2E | `npx playwright test e2e/smoke.spec.ts` | **4/4 passed, 1 skipped** (the cookie-banner flow needs `COOKIE_CONSENT_ENABLED`) |

## Pending / Next Priorities

- Asaas incoming webhook verification and reconciliation with live sandbox/production credentials.
- Revenue analytics (MRR/churn) once live payment history is collected.
- Additional `saas-kit` CLI generators (`new`, `make:crud`, `make:workflow`, `make:integration`, `upgrade`) as framework APIs stabilize toward `laravel-rust 1.0`.

## Risks

- `laravel-rust` is currently `0.3.0` (pre-1.0); mitigated by Cargo lockfile pinning, dual-profile CI, and compile-time regression tests.
