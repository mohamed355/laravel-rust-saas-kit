# Acceptance — SPEC-028

Scenarios are stated in Given/When/Then in `spec.md` (Acceptance Criteria).
Each AC maps to the automated evidence in `verification.md`; no AC is
accepted by manual inspection alone where a test exists.

Evidence summary: saas-kit doctor exit 0; make:module smoke (Widget generated, build green after wiring, cleaned).

## Package composition acceptance
# Package composition acceptance

- [x] AC-003. Full and Minimal standalone tests pass and existing routes, migrations, MFA and CLI entry points are retained. See the results in [verification.md](verification.md).
- [x] AC-004. A separate Cargo host boots with package + local providers, renders the Projects page through its own Inertia template, and verifies both authorized and denied writes. See the independent consumer and fresh migration results in [verification.md](verification.md).
- [x] AC-005. A populated installation survives a kit revision update with the new provider wiring. Migration checks are recorded in [verification.md](verification.md).
