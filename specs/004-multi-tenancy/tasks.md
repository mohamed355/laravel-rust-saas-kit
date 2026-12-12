# Tasks — SPEC-004: Multi-Tenancy

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Organizations/memberships schema + models | migration 000005 | factories + tenancy tests | VERIFIED |
| T-002 | TenantContext (membership-resolved) | `src/support/tenancy.rs` | `tests/tenancy.rs` | VERIFIED |
| T-003 | Community→Pro initial-org upgrade + backfill | `src/actions/tenancy.rs` | backfill + idempotency test | VERIFIED |
| T-004 | Session switching with membership revalidation | `organizations::switch` | `tests/switching.rs` (3) | VERIFIED |
| T-005 | Tenant-scoped projects (list/create/delete) | `projects.rs` handlers | `tests/organizations.rs` | VERIFIED |
| T-006 | Slug routing, cache/storage/channel namespacing, per-org rate limits | — | — | PLANNED |
| T-007 | PostgreSQL RLS evaluation as defense-in-depth | [Contract and rollout](tenant-foundation.md) | Synthetic fixture and real protected access paths | VERIFIED LOCALLY |
