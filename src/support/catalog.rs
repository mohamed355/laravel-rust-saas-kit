//! Framework capability catalog — the single source of truth behind the
//! public `/features` showcase and `/api/capabilities`.
//!
//! A capability is `available` only when it is implemented AND covered by
//! tests in this repository. Anything else is `in_progress` or `planned`,
//! mirroring `docs/architecture/framework-capability-matrix.md`.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
/// Capability.
pub struct Capability {
    /// Str.
    pub name: &'static str,
    /// Str.
    pub framework: &'static str,
    /// Str.
    pub edition: &'static str, // Community | Pro | Both
    /// Str.
    pub status: &'static str, // available | in_progress | planned
    /// Str.
    pub description: &'static str,
    /// Str.
    pub used_in: &'static str,
}

fn cap(
    name: &'static str,
    framework: &'static str,
    edition: &'static str,
    status: &'static str,
    description: &'static str,
    used_in: &'static str,
) -> Capability {
    Capability {
        name,
        framework,
        edition,
        status,
        description,
        used_in,
    }
}

/// Catalog.
pub fn catalog() -> Vec<Capability> {
    vec![
        cap(
            "Foundation & Container",
            "Foundation / Container / Context / Configuration",
            "Community",
            "available",
            "Typed app bootstrap, DI, execution context and env-based configuration.",
            "src/app.rs, src/config/",
        ),
        cap(
            "Routing & Middleware",
            "Routing / HTTP / Middleware",
            "Community",
            "available",
            "Async routing, middleware groups, model binding and intended redirects.",
            "src/routes/, src/http/",
        ),
        cap(
            "Inertia + React Frontend",
            "Inertia / View / Head",
            "Community",
            "available",
            "Server-driven React pages with shared props, SEO and Open Graph metadata.",
            "resources/js/, landing, dashboard, admin",
        ),
        cap(
            "Typed Models & Migrations",
            "Model / Database / Migrations / Pagination",
            "Community",
            "available",
            "Compile-time checked columns, relationships, factories and forward-only migrations.",
            "User, Project, Organization, Subscription models",
        ),
        cap(
            "Authentication & Sessions",
            "Authentication / Session / Cookies / Hash / Crypt",
            "Community",
            "available",
            "Register, login, logout, session guards, password hashing and guest redirects.",
            "auth handlers, tests/auth.rs",
        ),
        cap(
            "Validation",
            "Validation",
            "Community",
            "available",
            "Declarative rules on typed input structs with structured 422 errors.",
            "NewProject, NewInvitation, SubscribeRequest",
        ),
        cap(
            "Public API & Token Guard",
            "Routing / Authentication (request guards)",
            "Community",
            "available",
            "Versioned /api/v1 with hashed bearer API tokens (SHA-256 at rest).",
            "src/http/guards.rs, /api/v1/*",
        ),
        cap(
            "Health & Readiness",
            "Routing / Errors",
            "Community",
            "available",
            "Liveness/readiness endpoints for load balancers and Docker healthchecks.",
            "/health/live, /health/ready, /up",
        ),
        cap(
            "saas-kit CLI",
            "Console",
            "Community",
            "available",
            "setup, doctor and make:module generators with SDD spec + tests.",
            "src/bin/saas-kit.rs",
        ),
        cap(
            "Queue Jobs",
            "Queue / Schedule / Task",
            "Community",
            "available",
            "Native queued jobs dispatched by the scheduler to workers.",
            "PruneExpiredInvitations, daily schedule",
        ),
        cap(
            "Data Protection",
            "Validation / Session / Queue / Workflow / Console",
            "Community",
            "available",
            "Recorded acceptance of the legal texts, a JSON data export, account erasure after a grace period, a consent registry with an optional cookie banner, retention jobs and operator commands for requests that arrive by e-mail. The technical means only: no LGPD/GDPR compliance is claimed, and the legal texts are templates that need review.",
            "actions::consents, actions::data_export, actions::account_deletion, /profile/privacy, privacy:export, privacy:erase",
        ),
        cap(
            "Testing Toolkit",
            "Testing",
            "Community",
            "available",
            "Full-stack HTTP tests with factories, subsystem fakes and time travel.",
            "tests/ (39 tests)",
        ),
        cap(
            "Docker Local Stack",
            "Foundation (deployment)",
            "Community",
            "available",
            "PostgreSQL, Redis, MinIO and Mailpit via Compose; multi-stage non-root image.",
            "compose.yaml, Dockerfile",
        ),
        cap(
            "Organizations & Multi-Tenancy",
            "Model / Context / Middleware",
            "Pro",
            "available",
            "Shared-schema tenants, memberships, session org switching and tenant-scoped queries.",
            "TenantContext, /organizations",
        ),
        cap(
            "Invitations & Member Management",
            "Authentication / Authorization / Mail (planned)",
            "Pro",
            "available",
            "Hashed, expiring, single-use invitations; role changes, removal and ownership transfer with a valid-owner invariant.",
            "invitations.rs, members.rs",
        ),
        cap(
            "RBAC",
            "Authorization",
            "Pro",
            "available",
            "Owner/admin/billing/member/viewer roles enforced in the backend on every mutation.",
            "TenantContext::can, members/projects handlers",
        ),
        cap(
            "Subscriptions & Plans",
            "Model / Validation",
            "Pro",
            "available",
            "Persisted subscriptions with an explicit state machine mapped from provider states; Stripe checkout creates them live and signed webhooks activate them (proven end-to-end in sandbox).",
            "actions::billing, /api/v1/billing/*",
        ),
        cap(
            "Entitlements & Usage Metering",
            "Model / Cache (planned)",
            "Pro",
            "available",
            "Per-plan limits and idempotent, per-tenant usage counters (api.requests.monthly).",
            "actions::metering, usage tables",
        ),
        cap(
            "Feature Flags",
            "Feature Flags / Lottery",
            "Pro",
            "available",
            "Native per-user flags (early_access, beta_workflows), checked live on the showcase for signed-in users.",
            "src/features.rs",
        ),
        cap(
            "Durable Workflows",
            "Workflow",
            "Pro",
            "available",
            "Native durable workflows (onboarding, trial, data export, organization deletion) that sleep, persist steps and resume after restarts — proven by a worker-kill recovery drill.",
            "src/workflows/, tests/workflows*.rs",
        ),
        cap(
            "Audit Trail",
            "Event / Model",
            "Pro",
            "available",
            "Append-only audit of auth, member, billing and organization events.",
            "AuditLog, /admin/audit",
        ),
        cap(
            "Platform Admin",
            "Authorization / Inertia",
            "Pro",
            "available",
            "Global admin console gated by an explicit platform flag (404 for everyone else), with per-user feature-flag management and failed-job inspection.",
            "/admin, /admin/audit, /api/v1/admin/*",
        ),
        cap(
            "API Keys",
            "Authentication (request guards)",
            "Pro",
            "available",
            "Revocable, scoped, optionally expiring API keys; only SHA-256 hashes are stored and the full token shows exactly once.",
            "handlers/api_keys.rs, tests/api_keys.rs",
        ),
        cap(
            "Payments (Stripe / Asaas)",
            "HTTP Client / Queue",
            "Pro",
            "available",
            "Stripe validated end-to-end live in sandbox: hosted checkout paid with a test card, signed webhooks delivered via CLI forwarding, subscription activated from invoice.paid. Asaas Pix also runs behind the boundary. Fake provider is dev-only and forbidden in production.",
            "support/asaas.rs, actions::billing",
        ),
        cap(
            "Notifications",
            "Mail / Notification / Slack / SMS",
            "Pro",
            "available",
            "Queued e-mail delivery with retries, per-user in-app center, channel preferences (transactional notices unmutable) and per-event dedupe keys.",
            "jobs/send_invitation_email.rs, /api/v1/notifications",
        ),
        cap(
            "File Storage",
            "Storage (local / S3)",
            "Pro",
            "available",
            "Tenant-namespaced private files with per-plan byte limits and 5-minute signed download URLs; orphan cleanup job included.",
            "handlers/files.rs, jobs/prune_orphan_files.rs",
        ),
        cap(
            "Search API & Command Palette",
            "Search",
            "Pro",
            "available",
            "Tenant- and RBAC-filtered search over projects, files and organizations, wired into the app shell as a Ctrl+K command palette; foreign tenants return zero results and counts.",
            "handlers/search.rs, GET /api/v1/search",
        ),
        cap(
            "Realtime",
            "Broadcast / WebSockets (Reverb)",
            "Pro",
            "available",
            "Private per-user and per-organization channels authorized by membership, with live ProjectCreated/MemberJoined broadcasts wired into the dashboard via Echo.",
            "routes/channels.rs, tests/realtime.rs",
        ),
        cap(
            "Outgoing Webhooks",
            "HTTP Client / Queue / Event",
            "Pro",
            "available",
            "Signed (HMAC over timestamp+payload), SSRF-validated webhook endpoints with retried, recorded deliveries.",
            "handlers/webhooks.rs, jobs/deliver_webhook.rs",
        ),
        cap(
            "AI Gateway",
            "HTTP Client / Stream",
            "Pro",
            "available",
            "Optional provider gateway with encrypted BYOK per organization, persisted conversations with history, streamed replies and per-tenant token metering before calls. Upstream token streaming depends on the provider.",
            "support/ai.rs, /ai playground",
        ),
        cap(
            "Observability",
            "OpenTelemetry / Logging / Tracing",
            "Pro",
            "available",
            "Native OpenTelemetry (env-configured OTLP), deep readiness degrading to 503 JSON, live admin metrics with written definitions and Grafana dashboard examples.",
            "Cargo opentelemetry feature, /api/health/ready",
        ),
        cap(
            "Internationalization",
            "Inertia / Time / Str",
            "Pro",
            "available",
            "en-US (primary), pt-BR and es-ES across the landing, auth pages, authenticated chrome and admin, with a persisted per-user preference, Intl money/date/plural helpers and localized invitation e-mails. Long-form documentation stays in English by editorial decision.",
            "resources/js/i18n.ts",
        ),
    ]
}
