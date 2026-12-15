# SPEC-004 — PostgreSQL tenant foundation

## Scope and access paths

The protected kit table is `ai_provider_configs`. Its tenant ownership is non-null, unique per organization, and references `organizations` with cascading deletion. The existing API GET and PUT and the provider lookup for API chat, streaming chat and the web playground all execute through the same membership-resolved transaction. PUT still requires `ApiManage`. The credential is encrypted and redacted as before. Remote provider calls run after the protected transaction ends. The organization deletion workflow uses the parent foreign-key cascade. Platform admins get no exception for this table. Organization owners and admins use the normal membership checks.

| Classification | Tables and access boundaries |
| --- | --- |
| Shared identity and user-owned state | users, sessions, mfa_recovery_codes, user_preferences, notification_preferences, app_notifications. Session guards and per-user routes manage these. |
| Tenant root and associations | organizations, organization_memberships, organization_invitations. Authenticated switcher, invitations, organization administration, billing and verified worker workflows use these. |
| Tenant-owned or parent-scoped | ai_provider_configs, ai_conversations, ai_messages, projects, files, subscriptions, usage_records, usage_counters, api_keys, webhook_endpoints, webhook_deliveries. Each still uses its existing authorization. Projects also has user-owned rows in Minimal. Only ai_provider_configs is in the kit policy migration. |
| Privileged and operational | audit_logs, incoming_webhook_events, migrations, cache and locks, jobs, failed_jobs, job_batches, workflows, features. Rely on existing platform authorization, verified ingress and worker or framework-specific entry points. |

## Transaction contract

Obtain the user from the existing guard. Resolve the tenant through membership, the validated session selection or an API key already bound to that organization. Check the domain permission before the transaction. The closure runs on the default PostgreSQL writer connection with its own transaction or savepoint. Use the provided transaction handle for raw SQL. Await model queries within the closure on the same default connection, then return before external I/O or spawning tasks. A nested call can reuse a matching context. A conflicting tenant fails closed. Restore an inherited blank context before releasing a savepoint. Missing, empty and malformed settings match no protected rows. Transaction-local PostgreSQL settings can be set by a principal with arbitrary SQL capability, so membership authorization still determines which scope the application may use.

Set up a migration-owner login and a distinct runtime login with neither table or schema ownership nor membership in the owner role. Deny SUPERUSER, BYPASSRLS, CREATEROLE and DDL/TRUNCATE rights for runtime. Apply forward migrations using the owner credential. Boot and run everyday commands with the restricted runtime credential. Separate platform-admin authorization from database privileges. Use an audited maintenance connection and an explicit tenant per transaction for scoped maintenance. Confirm connection routing before making any use of a transaction pooler.

## Deployment and recovery

Coordinate the code deployment and forward migrations in a maintenance window. Drain old application processes before activating the policies, since legacy direct queries will no longer see protected rows. Back up and verify the protected rows and ledger first, migrate once with a separate login, verify ordinary and cross-tenant cases, and then start the updated application under the restricted login. The migration adds no columns or relationship changes. If reverting to a binary that predates the transaction contract, coordinate a forward policy reversal with the application rollback and keep its authorization predicates in force. The old binary alone cannot restore access. Review any maintenance and rollback event separately. The policy applies to ai_provider_configs. External pooled connections and production rollout remain separate qualifications.
