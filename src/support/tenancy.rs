//! Tenant context (SPEC-004, `KIT-REV-02`, `KIT-REV-05`).
//!
//! The tenant is always resolved from an authenticated user membership —
//! never trusted from a client-supplied id alone. Web handlers honor the
//! active organization stored in the session (failing closed on writes if
//! membership was revoked), and API handlers honor the `organization_id`
//! bound to the presenting `ApiKey`.

use laravel::{db, prelude::*};
use sha2::{Digest, Sha256};

use crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY;
use crate::models::{ApiKey, Organization, OrganizationMembership, User};
use crate::support::authorization::{Permission, Role};

#[derive(Debug, Clone)]
/// Tenant context.
pub struct TenantContext {
    /// Organization.
    pub organization: Organization,
    /// Role within the organization (`owner`/`admin`/`billing`/`member`/`viewer`).
    pub role: String,
}

impl TenantContext {
    /// Runs an authorized operation on the default PostgreSQL writer.
    ///
    /// Resolve this context from membership and check the operation's permission before calling
    /// this method. Perform all protected I/O on this transaction's connection. Await that work
    /// before returning. Nested calls can reuse the same tenant, and restore the parent context.
    pub async fn transaction<T>(
        &self,
        work: impl AsyncFnOnce(&mut db::Transaction<'_>) -> laravel::Result<T>,
    ) -> laravel::Result<T> {
        let organization = self.organization.id;
        if organization <= 0 || self.typed_role().is_none() {
            laravel::abort!(403);
        }

        let tenant = organization.to_string();
        db::transaction(async |tx| {
            let nested = tx.level() > 1;
            let previous: Option<String> =
                db::query!(tx, "SELECT coalesce(current_setting('saas.tenant_id', true), '')")
                    .scalar()
                    .await?;
            let previous = previous.unwrap_or_default();
            if !previous.is_empty() && (!nested || previous != tenant) {
                laravel::abort!(403, "Conflicting tenant transaction.");
            }

            if previous != tenant {
                set_transaction_tenant(tx, &tenant).await?;
            }
            let result = work(tx).await?;
            // Releasing a savepoint can retain SET LOCAL values in the surrounding transaction.
            if previous != tenant {
                set_transaction_tenant(tx, &previous).await?;
            }
            Ok(result)
        })
        .await
    }

    /// Resolves tenant context for a specific organization when membership exists.
    pub async fn for_user(user: &User, organization_id: i64) -> laravel::Result<Option<Self>> {
        let membership = OrganizationMembership::first_where(
            OrganizationMembership::organization_id.eq(organization_id) & OrganizationMembership::user_id.eq(user.id),
        )
        .await?;

        let Some(membership) = membership else {
            return Ok(None);
        };

        let organization = Organization::find(organization_id).await?;

        Ok(organization.map(|organization| Self {
            role: membership.role.clone(),
            organization,
        }))
    }

    /// The user's first membership organization, provisioning the initial
    /// organization (Minimal -> Full upgrade) when none exists yet.
    pub async fn initial_for_user(user: &User) -> laravel::Result<Self> {
        let organization = crate::actions::tenancy::ensure_initial_organization(user).await?;
        let membership = OrganizationMembership::first_where(
            OrganizationMembership::organization_id.eq(organization.id) & OrganizationMembership::user_id.eq(user.id),
        )
        .await?;

        let Some(membership) = membership else {
            laravel::abort!(403, "You no longer belong to the organization.");
        };
        Ok(Self {
            role: membership.role,
            organization,
        })
    }

    /// Tenant stored in the session by the organization switcher (for reads).
    /// Honors the session value when membership still exists; falls back to
    /// the initial organization otherwise.
    pub async fn active_for_user(user: &User, session_organization_id: Option<i64>) -> laravel::Result<Self> {
        if let Some(organization_id) = session_organization_id
            && let Some(context) = Self::for_user(user, organization_id).await?
        {
            return Ok(context);
        }

        Self::initial_for_user(user).await
    }

    /// Fail-closed tenant resolution for web write operations (`KIT-REV-02`):
    /// if the session explicitly selected an organization whose membership was
    /// revoked, aborts with 403 instead of silently writing to another tenant.
    pub async fn active_for_write(user: &User, session_organization_id: Option<i64>) -> laravel::Result<Self> {
        if let Some(organization_id) = session_organization_id {
            match Self::for_user(user, organization_id).await? {
                Some(context) => return Ok(context),
                None => laravel::abort!(403, "You no longer belong to the active organization."),
            }
        }

        Self::initial_for_user(user).await
    }

    /// Convenience helper resolving the active read tenant directly from a web `Session`.
    pub async fn from_session(user: &User, session: &Session) -> laravel::Result<Self> {
        let active: Option<i64> = session.get(ACTIVE_ORGANIZATION_KEY);
        Self::active_for_user(user, active).await
    }

    /// Convenience helper resolving the active write tenant (fail-closed) directly from a web `Session`.
    pub async fn from_session_for_write(user: &User, session: &Session) -> laravel::Result<Self> {
        let active: Option<i64> = session.get(ACTIVE_ORGANIZATION_KEY);
        Self::active_for_write(user, active).await
    }

    /// Returns the organization bound to a presenting scoped `ApiKey`, if any.
    /// Aborts with 401 when the key does not belong to `user` or is expired.
    pub async fn api_key_organization_id(user: &User, request: &Request) -> laravel::Result<Option<i64>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let hash = hex::encode(Sha256::digest(token));
        let Some(key) = ApiKey::first_where(ApiKey::token_hash.eq(hash)).await? else {
            return Ok(None);
        };

        if key.user_id != user.id || key.is_expired() {
            laravel::abort!(401, "Invalid or expired API key.");
        }

        Ok(Some(key.organization_id))
    }

    /// Resolves the tenant for an API request (`KIT-REV-02`): when authenticated
    /// with a scoped `ApiKey`, binds strictly to `key.organization_id` (403 if
    /// membership was revoked). Legacy per-user tokens fall back to `initial_for_user`.
    pub async fn for_api_request(user: &User, request: &Request) -> laravel::Result<Self> {
        if let Some(organization_id) = Self::api_key_organization_id(user, request).await? {
            return match Self::for_user(user, organization_id).await? {
                Some(context) => Ok(context),
                None => laravel::abort!(403, "You no longer belong to this API key's organization."),
            };
        }

        Self::initial_for_user(user).await
    }

    /// Resolves a path-targeted organization for an API request, enforcing that
    /// any presenting scoped `ApiKey` is bound to that exact organization.
    pub async fn for_api_organization(user: &User, request: &Request, organization_id: i64) -> laravel::Result<Self> {
        if let Some(bound_organization_id) = Self::api_key_organization_id(user, request).await?
            && bound_organization_id != organization_id
        {
            laravel::abort!(403, "API key is not scoped to this organization.");
        }

        match Self::for_user(user, organization_id).await? {
            Some(context) => Ok(context),
            None => laravel::abort!(404),
        }
    }

    /// Returns the typed `Role` for this tenant membership.
    pub fn typed_role(&self) -> Option<Role> {
        Role::parse(&self.role)
    }

    /// Checks a typed `Permission` against this tenant role (fails closed).
    pub fn can_permission(&self, permission: Permission) -> bool {
        self.typed_role().is_some_and(|role| role.grants(permission))
    }

    /// Checks a dotted permission string by parsing into `Permission` (fails closed).
    pub fn can(&self, permission: &str) -> bool {
        Permission::parse(permission).is_some_and(|perm| self.can_permission(perm))
    }
}

async fn set_transaction_tenant(tx: &mut db::Transaction<'_>, tenant: &str) -> laravel::Result<()> {
    db::query!(tx, "SELECT set_config('saas.tenant_id', {tenant}::text, true)")
        .scalar::<String>()
        .await?;
    Ok(())
}
