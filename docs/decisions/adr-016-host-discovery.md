# ADR-016: Keep automatic discovery in the kit

**Status.** Proposed.

**Context.** Laravel Rust scans the library named `app` automatically. A host cannot rely on the same automatic registration for a differently named crate.

**Decision.** Keep the kit library name to preserve standalone behavior, existing imports and discovery. A consuming application names its own library differently and explicitly discovers its configuration and registrations in a provider. The application owns guard selection. At boot the kit checks the user type through the public registry in the already linked framework HTTP crate.

**Alternative.** Renaming the kit would preserve automatic discovery for the host but require migrating existing kit consumers and explicitly registering each kit subsystem.

**Consequence.** Hosts must register items outside registrar discovery separately, including feature flags. See the [tested host](../../tests/fixtures/consumer/src/lib.rs). Template and asset delivery remain separate from Cargo.
