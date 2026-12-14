# Public Roadmap

All build profiles (`--no-default-features` Minimal and default `pro` Full) are **100% Open Source under the MIT License** ([ADR-014](docs/decisions/adr-014-mit-open-source-license.md)).

## Shipped & Verified

- **M1 — Foundation:** Auth, mandatory TOTP MFA, dashboard shell, design system, removable `Projects` example, landing/features/docs, `saas-kit` CLI (`setup`, `doctor`, `make:module`), Docker local stack.
- **M2 — Multi-Tenancy & Commercial Core:** Organizations, hashed expiring invitations, typed RBAC (`Role`/`Permission`), fail-closed session writes & API-key tenant binding, Stripe Checkout/Portal/Webhooks, entitlements & atomic metering, feature flags, admin console, 365-day audit trail.
- **M3–M4 — Operational Platform:** Durable workflows (onboarding, trial, export, org deletion), queues & scheduled jobs, private file storage with SQL quota enforcement, signed DNS-pinned SSRF-safe webhooks, tenant-filtered search, realtime channels, optional Asaas Pix (Brazil), optional BYOK AI Gateway, OpenTelemetry, i18n (`en-US`, `pt-BR`, `es-ES`).
- **M5–M6 — Security, Hardening & Cloud Delivery:** Full security CI (`Gitleaks`, `cargo-audit`, `cargo-deny`, `OSV-Scanner`, `Semgrep`, `Trivy`, `actionlint`, `zizmor`, CycloneDX SBOM, Cosign), transactional concurrency locks (`PR #26`), chaos & backup/restore drills, k6 benchmarks, 100% MIT open-source distribution, and Google Cloud Run deployment pipeline.
- **M7 — Data Protection & Privacy (technical controls):** Recorded acceptance of versioned Terms and Privacy Policy, JSON data export, account erasure after a grace period, e-mail change with ownership proof, consent registry with an optional cookie banner, retention jobs and operator commands (`privacy:export`, `privacy:erase`), with a tested data map. Technical means only: no LGPD/GDPR compliance is claimed, and the legal texts are templates that need review.

## Planned Next

- Asaas incoming webhook verification and reconciliation with production credentials.
- Revenue analytics (MRR/churn) once real payment history is available.
- Additional `saas-kit` CLI generators (`new`, `make:crud`, `make:workflow`, `make:integration`, `upgrade`) aligned with future `laravel-rust` releases.

Only shipped-and-verified items are listed under **Shipped & Verified**; everything under **Planned Next** is not yet implemented.
