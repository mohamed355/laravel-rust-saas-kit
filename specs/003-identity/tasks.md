# Tasks — SPEC-003: Identity

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Register/login/logout + dashboard | commit `4813be4` | `tests/auth.rs` (4) | VERIFIED |
| T-002 | API token hash column + request guard support | migration 000004, `src/models/user.rs` | `tests/projects.rs` guest 401 | VERIFIED |
| T-003 | E-mail verification + password reset flows | handlers/verification.rs, handlers/passwords.rs | tests/verification.rs (3) | VERIFIED |
| T-004 | Mandatory MFA for interactive sessions: TOTP + one-time recovery codes | `totp-rs` 6.0.0, `handlers/mfa.rs`, `support/mfa.rs`, forward migration | `tests/auth.rs`, `tests/realtime.rs` | IMPLEMENTED |
| T-005 | OAuth (Google/GitHub) after version validation | — | — | PLANNED |
| T-006 | Profile + password change; sessions UI (account deletion and data export moved to SPEC-031) | handlers/profile.rs (profile part) | tests/profile.rs (3) | IN_PROGRESS |
