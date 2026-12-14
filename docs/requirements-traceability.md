# Requirements Traceability

Updated: 2026-12-14 (after package composition in PR `#45`; before that on 2026-12-12, after SPEC-031 data protection controls; before that PR `#24` security hardening and PR `#26` MIT migration & review hardening). Every functional/security requirement cluster maps to its spec, implementation, and proving tests.

| Req cluster | Spec | Implementation | Proving Tests / Verification | State |
|---|---|---|---|---|
| Product foundations & vision | SPEC-000 | Skeleton bootstrap, landing, `/features`, `/docs` | `tests/welcome.rs`, `tests/showcase.rs`, E2E | VERIFIED |
| Foundation, health, CLI, upgrade path | SPEC-001 | `health.rs`, `saas-kit` CLI, Minimal→Full migrations | `tests/projects.rs`, `tests/upgrade.rs`, `saas-kit doctor` | VERIFIED |
| Design system, landing, docs | SPEC-002 | `Welcome.tsx`, `Features.tsx`, `docs/registry.tsx` | `tests/welcome.rs`, `tests/showcase.rs`, `e2e/smoke.spec.ts` | VERIFIED |
| Identity, sessions & mandatory MFA | SPEC-003 | `auth.rs`, `mfa.rs`, `verification.rs`, `passwords.rs`, `profile.rs` | `tests/auth.rs`, `tests/mfa.rs`, `tests/account.rs` | VERIFIED |
| Tenant isolation (SEC) | SPEC-004 | `TenantContext` (`from_session_for_write`, `for_api_request`) | `tests/tenancy.rs`, `tests/organizations.rs`, `tests/review_hardening.rs` | VERIFIED |
| Typed RBAC enforcement (SEC) | SPEC-005 | `support/authorization.rs` (`Role`, `Permission`), admin gate | `tests/members.rs`, `tests/review_hardening.rs`, `tests/admin.rs` | VERIFIED |
| Organizations, invitations, members | SPEC-006 | `organizations.rs`, `invitations.rs`, `members.rs` (transactional locks) | `tests/organizations.rs`, `tests/invitations.rs`, `tests/members.rs`, `tests/review_hardening.rs` | VERIFIED |
| Money & provider boundary | SPEC-007 | `support/billing.rs`, `support/stripe.rs`, `support/asaas.rs` | `tests/billing.rs`, `tests/stripe.rs` | VERIFIED |
| Subscription lifecycle & webhooks | SPEC-008 | `actions/billing.rs`, `handlers/billing.rs`, `stripe_webhooks.rs` | `tests/subscriptions.rs`, `tests/stripe.rs`, `tests/review_hardening.rs` | VERIFIED |
| Entitlements & atomic metering | SPEC-009 | `actions/metering.rs`, usage tables, transactional quota locks | `tests/metering.rs`, `tests/files.rs`, `tests/review_hardening.rs` | VERIFIED |
| Feature flags | SPEC-010 | `src/features.rs`, `admin.rs` flag endpoints | `tests/admin.rs`, `tests/showcase.rs` | VERIFIED |
| Notifications | SPEC-011 | `actions/notify.rs`, `handlers/notifications.rs` | `tests/notifications.rs` | VERIFIED |
| Queue jobs | SPEC-012 | `jobs/` (pruning, webhook delivery, invitation mail), failed jobs | `tests/jobs.rs`, `tests/admin.rs` | VERIFIED |
| Durable workflows | SPEC-013 | `workflows/` (onboarding, trial, export, org deletion) | `tests/workflows.rs` | VERIFIED |
| Private storage | SPEC-014 | `handlers/files.rs` (SQL byte sum, path validation, signed URLs) | `tests/files.rs` | VERIFIED |
| Audit trail | SPEC-015 | `actions/audit.rs`, 365-day pruning job, admin views | `tests/admin.rs`, `tests/mfa.rs`, `tests/review_hardening.rs` | VERIFIED |
| Admin console | SPEC-016 | `handlers/admin.rs` (SQL `GROUP BY` metrics, 404 gate) | `tests/admin.rs` | VERIFIED |
| Public API & scoped API keys | SPEC-017 | `routes/api.rs`, `guards.rs`, `api_keys.rs`, `openapi.yaml` | `tests/api_keys.rs`, `tests/review_hardening.rs` | VERIFIED |
| Signed SSRF-safe webhooks | SPEC-018 | `support/webhooks.rs` (HTTPS, DNS pin), `handlers/webhooks.rs` | `tests/webhooks.rs` | VERIFIED |
| Tenant-filtered search | SPEC-019 | `handlers/search.rs` (`api_search`, `web_search`) | `tests/search.rs`, `e2e/smoke.spec.ts` | VERIFIED |
| Realtime private channels | SPEC-020 | `routes/channels.rs` (membership + MFA gate) | `tests/mfa.rs`, `tests/realtime.rs` | VERIFIED |
| Observability | SPEC-021 | OTel feature, stateless `/health/ready` & `/api/health/ready` | `tests/projects.rs`, chaos DB outage drill | VERIFIED |
| Analytics | SPEC-022 | `admin::metrics`, `docs/analytics-definitions.md` | `tests/admin.rs` | IMPLEMENTED (MRR awaits live billing data) |
| AI gateway (BYOK) | SPEC-023 | `support/ai.rs`, `handlers/ai.rs` (encrypted key preserved) | `tests/ai.rs`, `tests/review_hardening.rs` | VERIFIED |
| Internationalization | SPEC-024 | `support/i18n.rs`, `user_preferences`, `en-US`/`pt-BR`/`es-ES` | `tests/i18n.rs` | VERIFIED |
| Security hardening gates | SPEC-025 | `.github/workflows/security.yml`, `audit-2026-12.md`, `TRUSTED_PROXIES` | 7/7 CI + Security gates, `tests/review_hardening.rs` | VERIFIED |
| Deployment & recovery | SPEC-026 | `Dockerfile` (Chainguard 65532), `deploy-google-cloud.yml`, backup/chaos drills | Cloud Run smoke tests, `docs/release-checklist.md` | VERIFIED |
| Open-source MIT distribution | SPEC-027 | `LICENSE` (MIT, ADR-014), `scripts/check-licensing.sh`, `release.yml` | `sh scripts/check-licensing.sh`, `sh tests/release_tag.sh` | VERIFIED |
| Developer experience | SPEC-028 | `saas-kit` CLI (`setup`, `doctor`, `make:module`), `/docs/{slug}` | `saas-kit doctor`, `sh scripts/check-docs.sh` | VERIFIED |
| Package composition | SPEC-028 (FR-004, SEC-001) | `SaaSKitProvider`, `configure_auth` (`src/app.rs`), [ADR-016](decisions/adr-016-host-discovery.md) | `tests/fixtures/consumer/tests/composition.rs` (Rust CI job) | VERIFIED |
| Release readiness | SPEC-029 | `docs/release-checklist.md`, `CHANGELOG.md`, `PROJECT_STATUS.md` | Full dual-profile CI + Playwright E2E (pending external pentest & release sign-off in checklist) | IN_PROGRESS |
| Google Cloud Run deployment | SPEC-030 | `infra/gcp/`, `deploy-google-cloud.yml`, `guia-google-cloud.md` | Live Cloud Run deploy + smoke checks | VERIFIED |
| Data protection & privacy (technical controls) | SPEC-031 | `actions/consents.rs`, `actions/data_export.rs`, `actions/account_deletion.rs`, `workflows/delete_account.rs`, `handlers/legal.rs`, `handlers/consents.rs`, `handlers/cookie_consents.rs`, `console/privacy.rs` | `tests/legal_acceptance.rs`, `tests/privacy_center.rs`, `tests/account_erasure.rs`, `tests/consents.rs`, `tests/cookie_consent.rs`, `tests/privacy_data_map.rs`, `tests/privacy_retention.rs` | VERIFIED |
