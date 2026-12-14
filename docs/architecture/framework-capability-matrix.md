# Framework Capability Matrix — laravel-rust 0.3.0

Rechecked 2026-12-12 against crate `laravel-rust 0.3.0`, minimum Rust 1.99. Docs source: crate-bundled `docs/` (via `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`). Enabled features include `database-postgres`, `redis`, `sqs`, `s3`, `ses` and `opentelemetry`. A feature enabled in Cargo.toml never counts as Implemented.

States: Implemented / Verified / Optional / Not applicable / Blocked by framework / Planned.

| Capability | Docs evidence (0.3.0) | Module | State |
|---|---|---|---|
| Request forgery | `csrf.md`, `upgrade.md`, `errors.md` | Typed TokenMismatch handling for Inertia forms | Implemented |
| PostgreSQL | `database.md`, `migrations.md`, `upgrade.md` | Native driver and module-level migration registration | Implemented |
| Package composition | `packages.md`, `container.md` | `SaaSKitProvider` and `configure_auth` for a consuming application (`tests/fixtures/consumer`) | Implemented |
| Foundation / Container / Context / Configuration | `structure.md`, `container.md`, `context.md`, `configuration.md` | Core bootstrap (`src/app.rs`) | Verified (skeleton compiles) |
| Routing / HTTP / Middleware / Requests / Responses / URL | `routing.md`, `handlers.md`, `middleware.md` | Core + all modules | Verified (skeleton) |
| Validation | `validation.md` | All handlers (`Valid<T>`) | Implemented |
| Inertia / View / Head / Embed | `inertia.md`, `views.md`, `head.md` | Frontend | Verified (Welcome page) |
| Model / Database / Migrations / Pagination / Search | `models.md`, `migrations.md` (forward-only), `pagination.md`, `search.md` | Core + Projects | Implemented (search planned) |
| Authentication / Session / Cookies / Hash / Crypt | `authentication.md` (`Auth<User>::attempt`, `Authenticated<User>`) | Identity | Implemented (register/login/logout/dashboard, `tests/auth.rs`) |
| Authorization | `authorization.md` (`#[policy]`) | Authorization | Implemented (role matrix in TenantContext, `tests/members.rs`) |
| Verification / Passwords / Social Login | `verification.md`, `passwords.md`, `social-login.md` (Google/GitHub/Microsoft) | Identity | Planned (M1 basic / M2 full) |
| Cache / Redis | `cache.md`, `redis.md` | Core | Planned |
| Queue / Schedule / Task / Event | `queues.md`, `scheduling.md`, `tasks.md`, `events.md` | Jobs | Implemented (PruneExpiredInvitations + daily schedule, `tests/jobs.rs`) |
| Workflow (durable) | `workflows.md` (`#[workflow]`, `Run::step/sleep`, resume tokens) | Workflows | Implemented (OnboardUser demo, `tests/workflows.rs`) |
| Broadcast / WebSockets (Reverb) | `broadcasting.md`, `websockets.md` | Realtime | Planned (M3) |
| Storage | `filesystem.md` (local + S3) | Files | Optional (S3 enabled) |
| Mail / Notification / Slack / SMS | `mail.md`, `notifications.md`, `slack.md`, `sms.md` | Notifications | Planned (M3) |
| Feature Flags | `feature-flags.md` | Features | Implemented (early_access, beta_workflows; live on /features) |
| HTTP Client / Rate Limit / Stream | `http-client.md`, `rate-limiting.md` | API/Integrations/AI | Planned |
| Console / Process / Lottery / Time / Str / Errors / Numeric | `console.md`, `processes.md`, `lottery.md`, `time.md`, `strings.md`, `errors.md` | Core/CLI | Planned |
| Testing | `testing.md` (`#[laravel::test]`, subsystem fakes) | QA | Verified (skeleton tests) |
| OpenTelemetry | `tracing.md`; `opentelemetry` Cargo feature (enabled) | Observability | Optional (M4) |
| MFA TOTP / API keys / Webhook signing / Money type | No dedicated MFA guide in 0.3.0 docs index | Identity/API/Webhooks/Billing | App implements MFA with `totp-rs` 6.0.0; API keys and webhook signing use application modules; money is fixed-precision |

Limitations: 0.x is beta; breaking changes possible before 1.0. Migrations are forward-only. Every API above must pass a minimal compile proof in its milestone before definitive implementation.

- AWS (emulator): `s3`/`ses` features enabled with `aws-sdk-s3` pinned to 1.90.0 (newer cannot resolve: crypto-bigint ^0.7.10 missing); S3 disk proven against LocalStack, SES identity verified, SQS queue created. See `specs/021-observability/research-aws.md`.
