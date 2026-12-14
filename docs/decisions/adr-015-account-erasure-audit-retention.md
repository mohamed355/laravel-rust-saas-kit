# ADR-015: Account erasure keeps the audit trail

- **Status:** Accepted (SPEC-031, 2026-12-12)

**Context.** A data subject can ask for their account to be erased (LGPD art. 18, VI; GDPR art. 17). The same laws hold the controller accountable for what it does with personal data, and the kit's audit trail (`audit_logs`, SPEC-015) is how the operator investigates a security incident and shows what happened. Every table that names a user by a foreign key loses its rows with the user row. `audit_logs` is different: it has no foreign key, because an append-only trail must survive the records it talks about.

**Decision.** Erasing an account leaves its audit entries in place until the fixed retention of 365 days removes them, like every other entry. The entries keep the numeric user id as the actor and may keep it as the resource id; they hold no e-mail address, name or IP address, and ids are never reused. The entry that records the erasure itself (`privacy.account_erased`) is written the same way. Before the erasure, the user's export carries their own entries in the `audit_log` set.

**Alternatives.**
- *Delete the entries with the account.* It would also delete the evidence of the security events around the erasure and break the append-only promise of SPEC-015.
- *Set the user id to null.* It would keep the rows and lose who did what, which is the reason the trail exists.
- *Keep the entries forever.* It would fail the principle of keeping data no longer than needed.

**Consequences.**
- `audit_logs` is listed in `RETAINED` in `src/actions/account_deletion.rs`, with its reason, and `tests/privacy_data_map.rs` fails when a table that names a user is in none of the erasure lists.
- `docs/architecture/privacy-data-map.md` states the retention, and so does the privacy policy template.
- A deployment that must erase sooner changes the window in `src/jobs/prune_audit_logs.rs`; the rest of this decision stands.
