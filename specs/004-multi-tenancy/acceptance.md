# Acceptance — SPEC-004

Scenarios are stated in Given/When/Then in `spec.md` (Acceptance Criteria).
Each AC maps to the automated evidence in `verification.md`; no AC is
accepted by manual inspection alone where a test exists.

Evidence summary: tests/tenancy.rs, tests/organizations.rs, tests/switching.rs passing.

The PostgreSQL slice requires authorized route behavior, default denial outside the scope, atomic settings writes, and execution under a restricted login. Verify tenant switching, denied cross-tenant writes, membership revocation, rollback and context cleanup on a reused connection. [Contract and rollout](tenant-foundation.md).
