# ADR-011: Tenant Context Propagation

- **Status:** Accepted & Hardened (SPEC-004, updated 2026-12-05 in PR `#26`)

**Context.** Cross-tenant leaks usually come from implicit context: a stray id, a global, a stale session fallback, or an API key ignoring its bound organization. The context must be explicit and provable at every boundary.

**Decision.** `TenantContext` (organization + typed `Role`) is resolved from membership and passed explicitly through handlers, actions, jobs and workflows. Web reads use `TenantContext::from_session`, web writes use fail-closed `TenantContext::from_session_for_write` (403 if session membership was revoked, never silently falling back to another tenant), and API endpoints use `TenantContext::for_api_request` (strictly binding scoped `ApiKey::organization_id`). Jobs/workflows receive tenant identity as data (ids), never ambient globals. Cache keys, storage paths and channels are tenant-namespaced.

**Alternatives.** Trusting a client-sent tenant header/id (prohibited); global mutable tenant state (rejected: concurrency hazards); ORM-level automatic scoping without explicit context (rejected for now: hidden behavior, harder to audit).

**Consequences.** Slightly more verbose handlers in exchange for auditable isolation; cross-tenant tests exercise API, lists and member routes today, expanding per feature (SPEC-025).

**PostgreSQL application.** SPEC-004 adds a transaction-local organization setting to the verified slice. Resolve membership and permission first. Use the existing native transaction and role boundaries. See [current scope and recovery](../../specs/004-multi-tenancy/tenant-foundation.md).
