# Privacy data map (SPEC-031)

Where this application keeps personal data, why, for how long, and what
happens to it at export and at erasure. It covers the full schema; tables
marked **Pro** exist in the Pro edition only.

`tests/privacy_data_map.rs` reads this file. A table that holds a `user_id`,
`owner_id` or `email` column fails that test until it has a row here, and a
table that names a user must also be in one of the lists of
`src/actions/account_deletion.rs`. Add the row and the list entry in the same
change that adds the table.

The legal bases below are suggestions written by engineers, for the operator
to confirm with whoever is responsible for compliance. The operator of a
deployment is the controller of the account data. Inside an organization the
customer is usually the controller of the organization's content, and the
operator processes it on the customer's behalf; that depends on the
operator's terms.

## Reading the columns

- **Export** names the set inside the JSON the user downloads
  (`src/actions/data_export.rs`). "Not exported" means the operator answers a
  request about it by hand. A row that belongs to an organization is in the
  export only while the user is a member of that organization; a personal row
  always is.
- **Erasure** says what happens when an account is erased, after the grace
  period of `ACCOUNT_DELETION_GRACE_DAYS` (14). A cascading foreign key
  removes the rows with the user row. Nothing that other people rely on is
  erased: it goes to the owner of the organization that stays.

## Tables that name a user

| Table | Data | Purpose | Suggested basis | Retention | Export | Erasure |
| --- | --- | --- | --- | --- | --- | --- |
| `users` | Name, e-mail address, password hash, MFA secret (encrypted), recovery code hashes, API token, pending e-mail change | Account, sign-in, security | Contract (LGPD art. 7º, V; GDPR art. 6(1)(b)); security as legitimate interest | While the account is active, then 14 days after a deletion request | `account` | erased at the end of the grace period, which takes every row that names the user with it |
| `sessions` | User id, IP address, browser user agent, session state | Keeping the visitor signed in; security | Contract; legitimate interest | While the session is active (`SESSION_LIFETIME` minutes); deleted as soon as deletion is requested | `sessions` (IP address and user agent) | erased by an explicit delete, because the table has no foreign key |
| `legal_acceptances` | Legal document, its version, the moment of acceptance | Proving which Terms and Privacy Policy the user accepted | Accountability (GDPR art. 7(1); LGPD art. 8) | While the account is active | `legal_acceptances` | erased with the account (cascading foreign key) |
| `consent_records` | Purpose, granted or not, where the decision was made, policy version, keyed hash of the IP address, user agent | Proving each consent and each withdrawal | Consent (LGPD art. 8; GDPR art. 6(1)(a)); accountability | A user's rows: while the account is active. A visitor's rows: `CONSENT_RECORD_RETENTION_DAYS` (365) | `consents`, without the IP hash | erased with the account (cascading foreign key); an old visitor's rows are deleted daily once their retention ends |
| `user_preferences` | Locale, timezone | Interface language and time format | Contract; legitimate interest | While the account is active | `preferences` | erased with the account (cascading foreign key) |
| `notification_preferences` **Pro** | Per category: in-app and e-mail notices on or off | Respecting the user's choices | Contract; legitimate interest | While the account is active | `notification_preferences` | erased with the account (cascading foreign key) |
| `app_notifications` **Pro** | Title, body, category, read time. A body may quote the e-mail address of an invited person | Telling the user what happened | Contract; legitimate interest | While the account is active | `notifications` | erased with the account (cascading foreign key); the address is first cut out of other users' notices |
| `api_keys` **Pro** | Name, scopes, token hash, expiry, last use | API access with a revocable key | Contract; security | Until revoked or expired, at most while the account is active | `api_keys`, without the hash | erased with the account (cascading foreign key), and deleted as soon as deletion is requested |
| `mfa_recovery_codes` | Hash of each one-time recovery code | Regaining access to the account | Security; legitimate interest | While the account is active | Not exported: secret material | erased with the account (cascading foreign key) |
| `data_exports` | Path and expiry of each export. The file holds what this page lists | Answering an access request | The data subject's right of access | `DATA_EXPORT_RETENTION_DAYS` (7) | `data_exports` | erased with the account (cascading foreign key), the files too; an expired export is deleted daily |
| `projects` | Name, description, status, author | The user's work, alone or in an organization | Contract | Until deleted | `projects` | erased with the account while it is the user's own, alone or through an organization they owned alone; transferred to the organization owner when the organization stays |
| `organization_memberships` **Pro** | Role in each organization | Access control | Contract | Until the membership ends or the account is erased | `memberships` | erased with the account (cascading foreign key) |
| `organizations` **Pro** | Owner, name, slug | Grouping an organization's data under one owner | Contract | Until deleted, after a 7-day grace period | `memberships`, `owned_organizations` | erased when the user owned it alone, after its subscriptions are cancelled; erasure of the user waits while other members remain |
| `files` **Pro** | Name, size, content type, storage key, and the bytes on the storage disk | Storing what the user uploaded | Contract | Until deleted | `files`, metadata without the bytes | erased with an organization the user owned alone, the blobs too; transferred to the organization owner when the organization stays |
| `webhook_endpoints` **Pro** | URL, event list, signing secret (encrypted) | Delivering an organization's webhooks | Contract | Until deleted | `webhook_endpoints`, without the secret | erased with an organization the user owned alone; transferred to the organization owner when the organization stays |
| `audit_logs` | Who did what: user id, organization id, action, resource type and id, time. No e-mail address, no IP address | Security investigation and accountability | Legitimate interest; legal obligation | 365 days, pruned daily | `audit_log` | retained for its 365 days with the numeric user id only, so the trail stays complete (ADR-015) |

## Other tables with personal data

| Table | Data | Purpose | Suggested basis | Retention | Export | Erasure |
| --- | --- | --- | --- | --- | --- | --- |
| `organization_invitations` **Pro** | Invited e-mail address, role, token hash, expiry, acceptance | Inviting a member | Contract with the inviting organization; a legitimate interest in answering its request, to be confirmed by the operator | 7 days, then deleted daily when not accepted | `pending_invitations` | invitations to the erased address are deleted at erasure |
| `ai_conversations` **Pro**, `ai_messages` **Pro** | Title and owner, then each message: role, content, token count | The AI assistant | Contract; the content also goes to the configured AI provider | Until deleted | `ai_conversations` | erased with the account (cascading foreign key), the messages with them |
| `features` **Pro** | Rollout flags an operator stored for a user, keyed by the user's id | Gradual rollout | Legitimate interest | While the account is active | `feature_flags`, every flag in effect | erased with the account |
| `subscriptions` **Pro** | Customer and subscription identifiers at the payment provider; plan and status | Billing | Contract; tax law | While the subscription exists, then as tax law requires | Not exported | kept with the organization; the customer record stays with the provider until it is deleted there |
| `webhook_deliveries` **Pro** | Event payload, response code, attempts | Letting an organization debug its webhooks | Contract | No retention job: until the endpoint is deleted | Not exported | erased with the endpoint (cascading foreign key) |
| `failed_jobs` | Job payload and error text | Debugging jobs that failed for good | Legitimate interest | `FAILED_JOBS_RETENTION_DAYS` (30), flushed daily | Not exported | deleted daily once retention ends |
| `jobs` | Payload of a job waiting to run | Running the queue | The purpose of the job | Until the job runs | Not exported | deleted when the job runs |
| `cache` | Rate-limiter keys, some built from a hash of the e-mail address | Abuse prevention | Legitimate interest | The limit's window, minutes | Not exported | expires by itself |

No job payload carries the e-mail address of a person who is not its
recipient: the invitation job reads the address from the invitation when it
runs. `incoming_webhook_events` keeps a payload hash only, and
`usage_records`, `usage_counters`, `job_batches` and `ai_provider_configs`
hold no personal data.

## Outside the database

- **Storage disk.** Uploaded files and generated exports. They are deleted
  as the rows above say; a backup made before an erasure still holds them
  until the backup is rotated.
- **Logs and traces.** Requests write to the configured log channel and
  traces go to the configured exporter. Keep e-mail addresses and request
  bodies out of both, and give them a retention of their own.
- **Service providers.** The mail delivery service, the payment provider and
  the AI provider each process data under their own terms. The privacy policy
  names them as recipients; the operator's agreements with them are not part
  of this application.
- **The browser.** The session cookie, and the encrypted `cookie_consent`
  cookie that holds the visitor's choices for six months.

## Serving a request

A signed-in user serves themself from `/profile/privacy`: export, e-mail
change, consent, deletion with the current password and MFA.

When the request arrives another way, by e-mail or a support ticket, an
operator with access to the server runs:

```shell
laravel privacy:export person@example.com   # queue the export, or show where it is
laravel privacy:erase person@example.com    # schedule erasure after a confirmation
```

Both find the user by e-mail address, whatever its case, and exit with
status 1 when no user has it, when an export already exists, or when
erasure is already pending or blocked by an organization with other members.
A second `privacy:export` run shows where the ready file is instead of
queuing another. `privacy:erase` asks for a confirmation, and the answer is
no when no terminal is attached, so an erasure cannot be scripted. Each run
writes an audit entry (`privacy.export_requested_by_operator`,
`privacy.deletion_requested_by_operator`) that names the user's id only.

The commands do not check who sent the request. Make sure of the requester's
identity before running one, keep that proof, and send the export through a
channel that only they can read.

## Retention settings

| Setting | Default | Applies to |
| --- | --- | --- |
| `ACCOUNT_DELETION_GRACE_DAYS` | 14 | The wait before an account is erased |
| `DATA_EXPORT_RETENTION_DAYS` | 7 | Generated exports, file and row |
| `CONSENT_RECORD_RETENTION_DAYS` | 365 | Consent decisions of visitors |
| `FAILED_JOBS_RETENTION_DAYS` | 30 | Jobs that failed for good |
| `SESSION_LIFETIME` | 120 | Minutes a session stays active |

Audit entries (365 days) and unaccepted invitations (7 days) have fixed
windows. The audit retention is fixed in `src/jobs/prune_audit_logs.rs`.
