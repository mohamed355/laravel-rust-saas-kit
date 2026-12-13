# SPEC-031: Data Protection & Privacy (LGPD / GDPR)

- **ID / Status:** SPEC-031 / IN_PROGRESS
- **Milestone / Edition:** M7 / Community (core) + Pro (organization data sets)
- **Rule:** Technical controls only. Nothing here is a compliance certification or an LGPD/GDPR compliance claim. Legal texts shipped with the kit are templates that require counsel review before use.

## Context / Problem / Objectives

The kit collects personal data (name, e-mail, sessions with IP address and user agent, projects, notifications, AI conversations) but gives people no way to see, correct, take or erase it. Registration records no acceptance of Terms or Privacy Policy, there is no consent record, and the only "export" (`src/workflows/export_organization_data.rs`) summarizes counts.

LGPD (Arts. 7º, 8º, 13, 15, 16, 18, 20) and GDPR (Arts. 5–8, 12–22, 25) require transparency, demonstrable consent, access, portability, rectification and erasure.

Objectives:

- Give every deployment (Community and Pro) the technical means for transparency, consent, data-subject rights and retention.
- Keep an explicit, tested data map that buyers extend for their own modules.

Relation to other specs: takes over "account deletion, data export" from SPEC-003 T-006; complements SPEC-013 (organization export and deletion) and SPEC-015 (audit retention).

SPEC-025 keeps "automatic LGPD/GDPR compliance claims" out of scope; this spec ships technical controls only.

## Scope

- Versioned legal documents (Terms, Privacy Policy) with per-user acceptance records, blocking re-acceptance when a version changes.
- Consent registry: append-only events per purpose, grant and withdrawal, evidence.
- Cookie consent banner and endpoint, disabled unless `COOKIE_CONSENT_ENABLED`.
- Data-subject export (JSON) generated on the queue, downloaded through an authorized route, pruned after retention.
- Account deletion: restriction at request time, grace period, cancellation, durable erasure workflow.
- E-mail change with proof of ownership of the new address.
- Operator commands to export and erase an account by e-mail.
- Retention: expired exports, old anonymous consent records, failed queue jobs; invitation job carries no e-mail.
- Data map documentation and a test that fails when a table referencing `users` is unclassified.

## Out of Scope

- Privacy endpoints on the public API (`/api/v1`) and OpenAPI changes.
- A platform-admin UI for tracking data-subject requests (console commands only).
- Breach/incident register and notification workflows to ANPD or a supervisory authority.
- DPIA or records-of-processing document generation.
- Counsel-approved legal texts; localized legal texts beyond pt-BR and en-US.
- Erasure from backups (backups age out; documented as a limitation).
- An organization-admin tool to erase one member's data inside a tenant.
- Soft deletes.

## Actors / User Stories

- **Visitor** — reads Terms and Privacy Policy before registering; chooses cookie categories when the banner is enabled.
- **User (data subject)** — accepts legal documents, grants and withdraws consents, exports data, corrects e-mail, requests and cancels account deletion.
- **Platform operator** — exports or erases an account named in an out-of-band request.
- **System** — runs the erasure workflow and the retention jobs.

## Functional Requirements

- FR-001: The application MUST publish versioned Terms and Privacy documents at public URLs and MUST record, per user and document, the accepted version and the time of acceptance.
- FR-002: Registration MUST require acceptance of every current legal document, validated server-side, before the account is created.
- FR-003: When the current version of any document differs from the user's latest acceptance, the application MUST require re-acceptance before any other authenticated use, keeping logout available.
- FR-004: The application MUST keep an append-only record per consent event (purpose, granted or withdrawn, source, policy version, timestamp, evidence) and MUST reject purposes outside the published list.
- FR-005: Withdrawing a consent MUST be as easy as granting it (same surface, same number of steps).
- FR-006: With `COOKIE_CONSENT_ENABLED`, the visitor's category choice MUST be stored for a bounded period and MUST be changeable at any time. With the flag off, the banner and its endpoints MUST NOT exist.
- FR-007: A user MUST be able to request a machine-readable (JSON) copy of their personal data and download it from an authenticated route that authorizes ownership.
- FR-008: The export MUST cover every data set in the data map and MUST NOT contain credentials or secrets: password hash, MFA secret, recovery codes, API tokens, storage keys, webhook and AI secrets.
- FR-009: Exports MUST expire and be deleted (file and row) after the configured retention.
- FR-010: A user MUST be able to request erasure with password confirmation. The request MUST restrict the account at once: sessions ended, tokens revoked, use blocked except the privacy page, legal pages and logout.
- FR-011: Erasure MUST run after the configured grace period unless cancelled, and MUST be cancellable until then.
- FR-012: Erasure MUST NOT delete data belonging to other people. Resources the user created inside surviving organizations transfer to the organization owner. Organizations the user owns alone are deleted with the account. An owned organization with other members blocks the request until ownership is transferred.
- FR-013: Audit entries MUST be written when an export is requested, downloaded or deleted, when deletion is requested, cancelled or completed, and when a consent is granted or withdrawn.
- FR-014: A user MUST be able to correct the e-mail address after confirming the password and proving ownership of the new address.
- FR-015: Console commands MUST let an operator export and erase an account by e-mail.
- FR-016: Queue payloads MUST NOT carry the invitee's e-mail (the job loads it when sending), and failed jobs MUST be pruned after the configured retention.
- FR-017: Every table that references `users` MUST be classified in the data map as exported, erased (cascade, transfer or explicit delete) or retained with a stated reason. A test MUST fail when such a table is unclassified.

## Non-Functional Requirements

- NFR-001: Core behavior MUST NOT depend on the `pro` feature; both editions MUST compile and pass tests.
- NFR-002: UI strings MUST exist in en-US, pt-BR and es-ES. Legal document texts ship as pt-BR and en-US templates; es-ES falls back to en-US.
- NFR-003: Documentation and the capability catalog MUST describe technical controls and MUST NOT claim LGPD/GDPR compliance.
- NFR-004: Export generation MUST run on the queue; request handlers stay thin.
- NFR-005: Migrations are forward-only and exist in both editions.

## Business Rules / Invariants

- BR-001: An account with a pending deletion request is restricted: its data is not processed except to complete or cancel the erasure.
- BR-002: A blocked erasure (a blocker appears during the grace period) fails loudly and leaves the account pending; it never deletes another person's data.
- BR-003: The export only includes rows of organizations where the user is a current member.
- BR-004: Audit rows outlive the erased account with a dangling `user_id` (ADR-015).

## Edge Cases / Failure Scenarios

- A user registered before this spec has no acceptance record: treated as pending at next login.
- The version of a document changes while a user is mid-session: the next navigation redirects to the acceptance page.
- Two export requests in a row: the second is refused while one is pending.
- The owner of an organization with other members asks for erasure: refused with the organizations that need a transfer.
- The erasure workflow finds a new blocker after the grace period: the step fails, the run is visible as failed.
- The export file is missing on disk when downloaded: 404.

## Security Requirements

- SEC-001: Export download and deletion MUST return 404 for anyone but the owner.
- SEC-002: The erasure request MUST require `current_password` and MUST be reachable from the web session only.
- SEC-003: The legal acceptance page MUST return only to a same-origin relative path (no open redirect).
- SEC-004: Consent evidence stores a keyed hash of the IP address, never the raw IP.
- SEC-005: Tenant isolation is unchanged (SPEC-004): the export never crosses organization boundaries the user does not belong to.
- SEC-006: The cookie-consent endpoint is public and MUST be rate limited.

## Acceptance Criteria

- AC-001: Given the registration form, when `terms` is not accepted, then the request fails with 422 and no user is created.
- AC-002: Given registration with `terms` accepted, when the user is created, then one acceptance row exists per current document with the current version.
- AC-003: Given a user whose latest acceptance of a document is outdated, when they open `/dashboard`, then they are redirected to the acceptance page, and after accepting they reach the page they asked for.
- AC-004: Given a user with current acceptances, when they open `/dashboard`, then it renders.
- AC-005: Given a guest, when they open `/legal/terms`, then it renders with status 200; an unknown document gives 404.
- AC-006: Given a user, when they request an export, when the queue runs, then the export is ready and its JSON contains every core data set and none of `password`, `mfa_secret` or `storage_key`.
- AC-007: Given user A's export, when user B requests its download, then the response is 404.
- AC-008: Given an expired export, when the prune job runs, then the row and the file are gone.
- AC-009: Given a deletion request with the wrong password, when submitted, then it is refused.
- AC-010: Given a valid deletion request, when submitted, then the account is marked, the token is cleared, the session ends, and `/dashboard` redirects to the privacy page.
- AC-011: Given a pending deletion, when the user cancels, then the mark is cleared and the account works again.
- AC-012: Given a pending deletion, when the grace period passes and the workflow advances, then the user row and its cascaded rows are gone and `privacy.account_erased` is audited.
- AC-013 (Pro): Given an owned organization with another member, when the owner requests erasure, then it is refused with 422; given an organization the user owns alone, when erasure completes, then the organization is gone; given resources the user created in a surviving organization, then they belong to the organization owner.
- AC-014: Given a valid e-mail change request, when the new address confirms the link, then the e-mail is replaced and verified; invalid or expired links change nothing.
- AC-015: Given a consent grant followed by a withdrawal, when the privacy page is read, then the purpose shows as withdrawn; an unknown purpose gives 404.
- AC-016: Given the banner disabled, when `/cookie-consent` is posted, then the response is 404 and no cookie is set; with the banner enabled, the cookie is set and the event recorded.
- AC-017: Given the database schema, when the data-map test runs in either edition, then every table with a `user_id` or `owner_id` column is classified.

## Dependencies / Constraints / Success Metrics

- Depends on SPEC-003 (identity, MFA), SPEC-012 (queue jobs), SPEC-013 (workflows), SPEC-015 (audit), SPEC-024 (i18n); organization data sets depend on the `pro` feature.
- Framework: `laravel-rust 0.1.4` (cookies, `accepted` rule, storage download, workflows).
- Success metrics: all ACs covered by automated tests in both editions; zero unclassified `user`-referencing tables.
