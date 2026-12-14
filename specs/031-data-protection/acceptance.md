# Acceptance — SPEC-031

Scenarios are stated in Given/When/Then in `spec.md` (Acceptance Criteria).
Each AC maps to the automated evidence in `verification.md`; no AC is
accepted by manual inspection alone where a test exists.

Evidence summary: `tests/legal_acceptance.rs` (AC-001 to AC-005),
`tests/privacy_center.rs` (AC-006 to AC-012, AC-014),
`tests/account_erasure.rs` (AC-013), `tests/consents.rs` (AC-015),
`tests/cookie_consent.rs` (AC-016), `tests/privacy_data_map.rs` (AC-017).
`tests/privacy_retention.rs` and `tests/notifications.rs` cover FR-015 and FR-016,
which have no scenario of their own. BR-003 has none either:
`the_export_leaves_out_organizations_the_user_no_longer_belongs_to` in
`tests/account_erasure.rs` covers it.
