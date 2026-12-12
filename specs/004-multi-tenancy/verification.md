# Verification — SPEC-004

- **Date:** 2026-12-02 (full-suite run)
- **Commands:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` (42 passed, 20 suites), `npm run types:check`, `npm run check`, `npm run build`
- **Result:** all gates green. tests/tenancy.rs, tests/organizations.rs, tests/switching.rs passing.
- **Residual gaps:** listed as PLANNED/BLOCKED tasks in `tasks.md`; nothing is marked VERIFIED without the evidence above.

## PostgreSQL isolation for AI provider settings

Base: Laravel Rust 0.3.0 at the standalone upgrade commit a91a6c2. Local tests used PostgreSQL 18.7.

- Offline locked build passed. The separate migration owner applied 26 migrations on a fresh database. A repeat found no pending migrations.
- One restricted-runtime integration test passed against the actual settings routes and database. It verified forced RLS, distinct table ownership, denial of owner-role assumption, a separate model per organization and zero rows visible without a tenant scope. A cross-tenant UPDATE affected zero rows. A scoped key received HTTP 403 for GET and PUT after its membership was deleted.
- The one-slot pool reused the same PostgreSQL backend. A write observed inside a transaction was rolled back, the original model remained, and context was cleared after commit, rollback and nested savepoint release.
- All five existing AI regression tests passed on separate disposable PostgreSQL databases, including encrypted BYOK credentials, conversations, streaming, guest rejection and fake-provider restrictions.
- See [contract and recovery](tenant-foundation.md) for the deployment requirements. The above results are local.
