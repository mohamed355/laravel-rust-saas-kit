# Verification — SPEC-028

- **Date:** 2026-12-02 (full-suite run)
- **Commands:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` (42 passed, 20 suites), `npm run types:check`, `npm run check`, `npm run build`
- **Result:** all gates green. saas-kit doctor exit 0; make:module smoke (Widget generated, build green after wiring, cleaned).
- **Residual gaps:** listed as PLANNED/BLOCKED tasks in `tasks.md`; nothing is marked VERIFIED without the evidence above.

## Laravel Rust 0.3.0 compatibility

- Preserve standalone boot, routes, authentication and tenant authorization with the released 0.3.0 framework.
- Register existing migrations with the 0.3.0 API while preserving their names and schema operations. Verify fresh and repeat migration behavior against PostgreSQL.
- Preserve Full and Minimal builds. Keep the security policy and PostgreSQL durability settings in place.

### Verification notes

The earlier combined qualification covered the standalone kit, an independent consumer, and an upgrade from populated 0.1.4 PostgreSQL data. The standalone upgrade branch keeps the dependency remediation as its base and carries the 0.3.0 compatibility changes in a separate commit.

Authenticated Projects benchmarks on the local development host showed inconsistent P99 ordering. PostgreSQL sampled WAL write and sync waits at transaction commit and session writes in both versions. Shared host load and a known local storage issue make these timings inconclusive for release performance. The findings identify database write stalls observed in QA. They cannot attribute the difference to the framework. Production performance is unqualified.

## Package composition on Laravel Rust 0.3.0

- AC-003: the CI checks of pull request #45 pass on the merged tree: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (Full), `cargo test --no-default-features` (Minimal) and the Playwright smoke suite.
- AC-004: `tests/fixtures/consumer` runs in the Rust CI job against PostgreSQL 18 with the workspace lockfile, after the two standalone suites. Missing guard rejected at boot. Guest redirected, owner rendered Projects through the host's minimal root template and wrote once, outsider denied host scope, viewer and outsider writes forbidden. The fixture does not bundle React pages.
- AC-005: recorded by the contributor before this branch merged `main`: kit revision `34ee031` through its `configure()` moved to the provider with explicit registration. Same framework, host routes and migration. 26 migrations on first boot, none pending after upgrade. Ledger and all sampled rows identical. Not re-run on the merged tree, which has 31 kit migrations: the upgrade needs a second checkout and a disposable database, so it stays a local check.

Both scripts run from `tests/fixtures/consumer` on Linux with Cargo, Python 3, `psql` and a disposable test `DATABASE_URL`. `build-upgrade.sh` takes a checkout that predates the provider and an empty output directory. `upgrade.sh` takes the two binaries it produced, and a second, empty PostgreSQL database in `DATABASE_URL`. Use absolute paths.

    out=$(mktemp -d)
    sh build-upgrade.sh "$PREVIOUS_KIT" "$out"
    DATABASE_URL="$UPGRADE_URL" sh upgrade.sh "$out/before" "$out/after"
