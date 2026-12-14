# Tasks — SPEC-031: Data Protection & Privacy (LGPD / GDPR)

| Task | Description | Depends on | Implementation (files/commits) | Test (TEST-###) | State |
|---|---|---|---|---|---|
| T-001 | Spec set, `Privacy` config section, spec registrations | — | `specs/031-data-protection/`, `src/config/privacy.rs`, `specs/README.md`, `scripts/check-sdd.sh`, `docs/requirements-traceability.md` | `sh scripts/check-sdd.sh` | VERIFIED |
| T-010 | Legal documents: versioned model, migration, acceptance records | T-001 | migration 000025, `src/models/legal_acceptance.rs`, `src/actions/consents.rs` | `tests/legal_acceptance.rs` (AC-002) | VERIFIED |
| T-011 | Registration requires acceptance of current documents | T-010 | `src/http/handlers/auth.rs`, `resources/js/pages/auth/Register.tsx` | `tests/legal_acceptance.rs` (AC-001) | VERIFIED |
| T-012 | Legal pages and blocking re-acceptance | T-010 | `src/http/handlers/legal.rs`, `require_legal_acceptance`, `resources/js/pages/Legal/*`, `resources/js/legal.ts` | `tests/legal_acceptance.rs` (AC-003, AC-004, AC-005) | VERIFIED |
| T-020 | Data export: model, job, download, pruning | T-001 | migration 000026, `src/models/data_export.rs`, `src/actions/data_export.rs`, `src/jobs/generate_data_export.rs`, `src/jobs/prune_privacy_records.rs`, `src/http/handlers/data_exports.rs` | `tests/privacy_center.rs` (AC-006, AC-007, AC-008), `tests/account_erasure.rs` | VERIFIED |
| T-021 | Account deletion: restriction, grace, workflow, cancellation | T-020 | migration 000027, `src/actions/account_deletion.rs`, `src/actions/organizations.rs`, `src/workflows/delete_account.rs`, `src/http/handlers/account_deletion.rs`, `require_active_account` | `tests/privacy_center.rs` (AC-009 to AC-012), `tests/account_erasure.rs` (AC-013) | VERIFIED |
| T-022 | Privacy Center page and transactional mail | T-020, T-021 | `src/http/handlers/privacy.rs`, `resources/js/pages/Privacy/Index.tsx`, `src/mail/privacy.rs`, `src/support/i18n.rs`, `resources/js/layouts/AppLayout.tsx` | `tests/privacy_center.rs`, `e2e/smoke.spec.ts` | VERIFIED |
| T-023 | E-mail change with ownership proof | T-021 | migration 000028, `src/http/handlers/email_changes.rs`, `resources/js/pages/Privacy/EmailConfirmed.tsx` | `tests/privacy_center.rs` (AC-014) | VERIFIED |
| T-030 | Consent registry | T-001 | migration 000029, `src/models/consent_record.rs`, `src/actions/consents.rs`, `src/http/handlers/consents.rs`, `src/http/handlers/privacy.rs` | `tests/consents.rs` (AC-015) | VERIFIED |
| T-031 | Cookie consent banner and endpoint | T-030 | `src/http/handlers/cookie_consents.rs`, `src/http/middleware/handle_inertia_requests.rs`, `resources/js/components/CookieBanner.tsx`, `resources/js/components/ConsentScript.tsx`, `resources/js/consent.ts`, `resources/js/pages/Privacy/Index.tsx` | `tests/cookie_consent.rs` (AC-016), `e2e/smoke.spec.ts` | VERIFIED |
| T-040 | Retention and operator commands | T-020, T-030 | `src/console/mod.rs`, `src/console/privacy.rs`, `src/config/privacy.rs`, `src/jobs/send_invitation_email.rs`, `src/jobs/prune_privacy_records.rs`, `src/http/handlers/invitations.rs`, `src/http/handlers/data_exports.rs` | `tests/privacy_retention.rs`, `tests/notifications.rs` | VERIFIED |
| T-041 | Data map, ADR-015, docs, capability catalog | T-021 | `docs/architecture/privacy-data-map.md`, `docs/decisions/adr-015-account-erasure-audit-retention.md`, `docs/decisions/README.md`, `docs/architecture/data-model.md`, `docs/known-limitations.md`, `resources/js/docs/registry.tsx`, `src/support/catalog.rs`, `src/http/handlers/showcase.rs` | `tests/privacy_data_map.rs` (AC-017) | VERIFIED |

States: NOT_STARTED | SPECIFIED | PLANNED | IN_PROGRESS | IMPLEMENTED | VERIFIED | BLOCKED | DEFERRED.
A task is VERIFIED only with its test passing and verification.md updated.
