use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

/// Handle inertia requests.
pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let session = request.session().ok();
        let status = session.and_then(|session| session.get::<String>("status"));
        let user: Option<User> = request.user().await?;

        let auth = user.as_ref().map(|user| {
            json!({
                "name": user.name,
                "is_platform_admin": user.is_platform_admin,
                "deletion_requested_at": user.deletion_requested_at,
            })
        });

        #[cfg(feature = "pro")]
        let active_tenant = if let Some(user) = user.as_ref() {
            let selected =
                session.and_then(|s| s.get::<i64>(crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY));
            let context = match selected {
                Some(org_id) => crate::support::tenancy::TenantContext::for_user(user, org_id).await?,
                None => {
                    if let Some(membership) = crate::models::OrganizationMembership::first_where(
                        crate::models::OrganizationMembership::user_id.eq(user.id),
                    )
                    .await?
                    {
                        crate::support::tenancy::TenantContext::for_user(user, membership.organization_id).await?
                    } else {
                        None
                    }
                }
            };
            context.map(|ctx| {
                json!({
                    "id": ctx.organization.id,
                    "name": ctx.organization.name,
                    "role": ctx.role,
                })
            })
        } else {
            None
        };

        #[cfg(not(feature = "pro"))]
        let active_tenant: Option<serde_json::Value> = None;

        let locale = match user.as_ref() {
            Some(user) => Some(crate::http::handlers::profile::locale_for(user).await),
            None => None,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => status,
            auth => auth,
            active_tenant => active_tenant,
            cookie_consent => crate::http::handlers::cookie_consents::shared(request),
            if let Some(locale) = locale {
                locale => locale,
            }
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
