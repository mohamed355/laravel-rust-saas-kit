# Plan — SPEC-028: Developer Experience

- **Spec / Status:** SPEC-028 / APPROVED (retroactive for CLI/docs slices)
- **Approach:** A std-only CLI binary (runs before the app exists), generators that emit spec+code+tests and print wiring instead of mutating registrations silently, and docs/showcase generated from the same catalog the API serves. Rejected: a Node-based CLI (splits the toolchain) and generators that auto-edit mod files (silent breakage).
- **Surfaces:** `src/bin/saas-kit.rs`, `README.md`, `resources/js/docs/registry.tsx`, `.agents/skills/` (framework skills from skeleton; kit skills expand per milestone).
- **Test strategy:** doctor run, generator smoke test (generated then removed), docs route tests.
## Package composition slice

Move kit-owned route, migration and web middleware registrations into a native `ServiceProvider`. Keep the existing standalone entry point and its schema dump. Call the documented kit session setup from the application's own `with_auth`. Reuse the kit models, handlers and permissions. A consumer owns its configuration overrides, frontend assets and business provider.

The package holds no second request pipeline, worker or migration ledger. The framework discovers app-crate registrations using the crate name `app`. Keep the kit library name and give the external host a distinct library name. Use its explicit provider to register host extensions. Retain existing migration basenames and verify fresh, repeat and existing database paths independently.

Use existing PostgreSQL feature suites and Playwright flows for the standalone app. Verify the consumer from its own Cargo root with no edits to the installed dependency. Compare baseline and candidate using the existing k6 approach on equivalent Release binaries, authenticated reads and matched operational settings.
