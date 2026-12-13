# Release Checklist (SPEC-029) — updated 2026-12-13

Every item links to evidence produced in this cycle. Anything without
evidence stays unchecked and blocks a Production Ready claim.

## Code & Tests
- [x] `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (both Full and Minimal profiles)
- [x] `cargo test --locked` — 181 tests (Full, 44 suites), `cargo test --no-default-features --locked` — 72 tests (Minimal, 44 suites); CI run 49045083718 on `main` at `d7c2540`
- [x] `npm run types:check`, `npm run check`, `npm run build`
- [x] Playwright E2E — `npm run test:e2e`: 4 flows passed in CI run 49045083718 (public pages, registration and projects, app shell navigation, privacy center); the cookie-banner flow in `e2e/smoke.spec.ts` runs only with `COOKIE_CONSENT_ENABLED` on
- [x] CI covers Rust (Full + Minimal), frontend, licensing/docs/security audits, and E2E (`.github/workflows/ci.yml`)

## Security
- [x] Cross-tenant isolation & scoped API key enforcement suites (API, lists, org-parameterized routes, members, invitations, files, search, channels, notifications, `tests/review_hardening.rs`)
- [x] Mandatory TOTP MFA with encrypted secrets, atomic replay counter, hashed recovery codes, per-IP/account throttles, and `session.regenerate()`
- [x] Security headers (CSP, Referrer-Policy, Permissions-Policy, production HSTS, `Cache-Control: no-store, private` on authenticated/secret-issuing routes + framework frame/nosniff)
- [x] `cargo audit` — 0 vulnerabilities; `cargo deny check` — 0 denied advisories/licenses/sources
- [x] `npm audit --audit-level=high` — 0 vulnerabilities
- [x] Secret scan (Gitleaks full history + fixture regression), Semgrep, Trivy (fs + Chainguard image), actionlint, zizmor (`.github/workflows/security.yml`)
- [x] Chaos (application level): webhook transient-failure recovery with retry (`tests/chaos.rs`), failed metering consumption rolls back fully, workflow sleep/resume across time travel
- [x] Chaos drill (infra): Redis container stopped live — app stayed healthy (sessions/cache/queue are database-backed in the default config) and recovered on restart
- [x] Chaos drill (DB transient failure): Postgres stopped live — stateless `/api/health/ready` returned degraded 503 JSON, framework `/up` stayed 200, automatic recovery on restart
- [x] Chaos drill (worker SIGKILL mid-delivery): queue worker killed during a 10s webhook delivery — delivery stayed pending with the job preserved, the restarted worker redelivered after reservation expiry (`delivered`, attempts recorded once)
- [x] Data protection (SPEC-031): legal acceptance (`tests/legal_acceptance.rs`), privacy center and e-mail change (`tests/privacy_center.rs`), account erasure (`tests/account_erasure.rs`), consent registry and cookie banner (`tests/consents.rs`, `tests/cookie_consent.rs`), retention jobs and operator commands (`tests/privacy_retention.rs`), and the data-map classification test (`tests/privacy_data_map.rs`)
- [ ] Independent penetration review — external, owner decision

## Data & Operations
- [x] Backup/restore drill executed (pg_dump → scratch DB, verified, dropped)
- [x] Migrations forward-only: `000000`–`000024` applied cleanly on PostgreSQL 17/18, and the five added by SPEC-031 (`000025`–`000029`, 30 in total) on PostgreSQL 18 in CI run 49045083718
- [x] k6 benchmarks: debug + release reports in `benchmarks/results/` (light endpoints)
- [x] CycloneDX SBOM generation + keyless Cosign image signing & provenance attestations (`.github/workflows/deploy-google-cloud.yml`)
- [x] Production Cloud Run deploy with same-region Artifact Registry (`us-central1`), BuildKit caches, `--cpu-boost`, `SESSION_ENCRYPT=true`, and Cloudflare custom-domain support (`docs/deployment/guia-google-cloud.md`)

## Distribution
- [x] Minimal/Full build separation via Cargo `pro` feature (both 100% MIT), both profiles tested in CI
- [x] Physical packaging & `saas-kit` cross-platform CLI release pipeline (`.github/workflows/release.yml`)
- [x] Stripe sandbox validation: live hosted Checkout paid with a test card, CLI-forwarded signed webhooks verified/deduped/processed, subscription activated from `invoice.paid` (`specs/007-billing/verification.md`)
- [ ] External crates.io / tagged release publication — owner authorization required

## Verdict
Core engineering, security hardening, and Cloud Run deployment readiness are verified; tagged external release publication and independent external penetration test remain explicit owner gates.

## Licensing (100% MIT Open Source, ADR-014) — verified 2026-12-06
- [x] Standard OSI-approved MIT License across `LICENSE`, `Cargo.toml` (`license = "MIT"`), `package.json` (`"license": "MIT"`), `README.md`, and ADR-014 — enforced by `scripts/check-licensing.sh` in CI.
- [x] Zero fair-code, revenue-donation, or Gumroad claims remaining on any public surface.
- [x] License map published in `THIRD_PARTY_NOTICES.md` (`LICENSE` = project MIT; `LICENSE.md` = upstream Laravel skeleton MIT retained).
