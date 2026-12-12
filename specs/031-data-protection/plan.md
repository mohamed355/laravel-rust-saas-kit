# Plan — SPEC-031: Data Protection & Privacy (LGPD / GDPR)

- **Spec / Status:** SPEC-031 / APPROVED
- **Decision date / Owner:** 2026-12-12 / mzet97

## Approach (recommended, with rejected alternatives)

Deliver in four independent phases, each shippable on its own: transparency, data-subject rights, consent and cookies, retention and operations.

- **Legal acceptance as its own table** (`legal_acceptances`, one row per user, document and version), with a blocking middleware. Rejected: a `terms_accepted_at` column on `users` (cannot represent per-document versions or history) and a non-blocking notice (no evidence that an updated document was shown).
- **Export as explicit collection functions per data set**, in `src/actions/data_export.rs`, with `#[cfg(feature = "pro")]` blocks for organization data. Rejected: a trait-based registry (speculative abstraction; buyers own the source and add a block).
- **Erasure as a durable workflow** with named steps, mirroring `DeleteOrganization`. Rejected: a daily sweep (no step-level retry for external calls).
- **Export served with `storage::download`** from an authorizing handler. Rejected: signed temporary URLs (a leakable bearer link for a full data copy).
- **Web routes only.** Erasure needs the current password and MFA, which exist only in the session.

## Code Surfaces (modules, handlers, models, migrations, frontend)

- Config: `src/config/privacy.rs`.
- Models and migrations 000025–000029: `legal_acceptance`, `consent_record`, `data_export`; `users` gains `deletion_requested_at` and pending e-mail columns.
- Actions: `src/actions/consents.rs`, `src/actions/data_export.rs`, `src/actions/account_deletion.rs`.
- Handlers: `legal.rs`, `privacy.rs`, `data_exports.rs`, `account_deletion.rs`, `email_changes.rs`, `consents.rs`, `cookie_consents.rs`.
- Middleware in `src/http/middleware/mod.rs`: `require_legal_acceptance`, `require_active_account`.
- Jobs: `generate_data_export.rs`, `prune_privacy_records.rs`. Workflow: `src/workflows/delete_account.rs`.
- Mail: `src/mail/privacy.rs`; strings in `src/support/i18n.rs`.
- Frontend: `resources/js/pages/Legal/*`, `resources/js/pages/Privacy/Index.tsx`, `resources/js/components/CookieBanner.tsx`, `resources/js/legal.ts`.

## Data Flow & Contracts touched

- Registration: `POST /register` gains the required `terms` field.
- New web routes: `/legal/{document}`, `/legal/accept`, `/profile/privacy` and its sub-resources, `/cookie-consent`, `/email/confirm/{user}/{token}`.
- Public paths in `is_public_path` grow for the legal documents, the cookie endpoint and the e-mail confirmation link.
- Shared Inertia props grow with `deletion_requested_at` and `cookie_consent`.

## Compatibility & Migration Impact

- All migrations are additive and forward-only, present in both editions.
- Existing users have no acceptance row and are asked to accept at the next login.
- The `User` factory creates current acceptances by default, so existing tests keep passing.

## Test Strategy (unit / integration / contract / E2E / security)

- Feature tests per area: `tests/legal_acceptance.rs`, `tests/privacy_center.rs`, `tests/account_erasure.rs` (Pro), `tests/consents.rs`, `tests/cookie_consent.rs`.
- Jobs and the workflow are tested directly (`app.job`, `app.workflow`, time travel), never through the scheduler.
- `tests/privacy_data_map.rs` introspects `information_schema` and fails on unclassified tables.
- Both editions: `cargo test` and `cargo test --no-default-features`.

## Risks & Mitigations

- The legal gate touches every authenticated page: the factory default keeps the suite green; the fallback is a mechanical test update.
- Cascading deletes on `users` destroy owned organizations, projects and files: handled by transfer rules and guarded by the data-map test.
- Framework is 0.x: every API is checked against the bundled 0.1.4 docs.

## Open Questions (None after checking the repo, or listed with owners)

- Whether to expose privacy rights on `/api/v1`: deferred, owner mzet97.
