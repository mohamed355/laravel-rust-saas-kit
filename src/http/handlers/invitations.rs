use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use sha2::{Digest, Sha256};

use crate::actions::{account_deletion, audit};
use crate::models::{Organization, OrganizationInvitation, OrganizationMembership, User};
use crate::support::authorization::Permission;
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// New invitation.
pub struct NewInvitation {
    #[transform(lowercase)]
    #[validate(required, email)]
    /// E-mail address.
    pub email: String,
    /// Role within the organization (owner/admin/billing/member/viewer).
    pub role: Option<String>,
}

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}

/// Creates an invitation and returns the plain token ONCE (only its hash
/// is persisted). Delivery by e-mail lands via the queued job.
pub async fn store(
    user: Authenticated<User>,
    organization: Organization,
    form: laravel::validation::ValidRequest<NewInvitation>,
) -> laravel::Result<Response> {
    let (input, request) = form.into_parts();
    let tenant = TenantContext::for_api_organization(&user, &request, organization.id).await?;
    if !tenant.can_permission(Permission::MembersInvite) {
        laravel::abort!(403, "Your role cannot invite members.");
    }

    let role = input.role.as_deref().unwrap_or("member").to_string();
    if !matches!(role.as_str(), "admin" | "billing" | "member" | "viewer") {
        laravel::abort!(422, "Invalid role.");
    }
    if account_deletion::closes_with_owner(&organization).await? {
        laravel::abort!(410, "This organization is being deleted.");
    }

    let token = laravel::str::random(40);
    let expires_at = (laravel::now() + 7.days()).timestamp();

    let invitation = create!(OrganizationInvitation {
        organization: &organization,
        email: &input.email,
        role: role,
        token_hash: hash_token(&token),
        expires_at: expires_at,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(organization.id),
        "member.invited",
        "organization_invitation",
        Some(invitation.id),
    )
    .await?;

    // Deliver by e-mail via the queue (SPEC-011/012). The job reads the
    // invitee's address from the invitation (SPEC-031). The plain token is
    // carried transiently in the accept link; only its hash is at rest.
    let app_url = laravel::config().app.url.trim_end_matches('/').to_string();
    let app_url = if app_url.is_empty() {
        "http://127.0.0.1:8000".to_string()
    } else {
        app_url
    };
    crate::jobs::send_invitation_email::SendInvitationEmail {
        invitation_id: invitation.id,
        accept_url: format!("{app_url}/invitations/{token}/accept"),
        locale: crate::http::handlers::profile::locale_for(&user).await,
    }
    .dispatch()
    .await?;

    Ok(Json(serde_json::json!({
        "invitation_id": invitation.id,
        "token": token,
        "expires_at": invitation.expires_at,
    }))
    .with_header("cache-control", "no-store, private"))
}

/// Accept.
pub async fn accept(
    user: Authenticated<User>,
    Params(token): Params<String>,
) -> laravel::Result<Json<serde_json::Value>> {
    let token_hash = hash_token(&token);
    let user_id = user.id;
    let user_email = user.email.clone();

    let (organization_id, role) = db::transaction_with_attempts(3, async move |_| {
        let invitation = OrganizationInvitation::query()
            .filter(OrganizationInvitation::token_hash.eq(token_hash.clone()))
            .lock_for_update()
            .first()
            .await?;

        let Some(mut invitation) = invitation else {
            laravel::abort!(404);
        };
        if invitation.accepted_at.is_some() || invitation.expires_at.is_past() {
            laravel::abort!(404);
        }
        if invitation.email != user_email {
            laravel::abort!(403, "This invitation belongs to a different e-mail.");
        }

        let Some(organization) = Organization::find(invitation.organization_id).await? else {
            laravel::abort!(404);
        };
        if account_deletion::closes_with_owner(&organization).await? {
            laravel::abort!(410, "This organization is being deleted.");
        }

        let organization_id = invitation.organization_id;
        let invited_role = invitation.role.clone();

        let existing = OrganizationMembership::first_where(
            OrganizationMembership::organization_id.eq(organization_id) & OrganizationMembership::user_id.eq(user_id),
        )
        .await?;

        let (membership_id, persisted_role) = if let Some(existing) = existing {
            (existing.id, existing.role)
        } else {
            let membership = create!(OrganizationMembership {
                organization_id: organization_id,
                user_id: user_id,
                role: &invited_role,
            })
            .await?;
            (membership.id, membership.role)
        };

        update!(invitation {
            accepted_at: Some(laravel::now().timestamp())
        })
        .await?;

        audit::record(
            Some(user_id),
            Some(organization_id),
            "member.joined",
            "organization_membership",
            Some(membership_id),
        )
        .await?;

        Ok((organization_id, persisted_role))
    })
    .await?;

    let event = crate::events::MemberJoined {
        organization_id,
        user_id: user.id,
    };
    if let Err(error) = event.dispatch().await {
        tracing::warn!(%error, "MemberJoined broadcast failed");
    }

    // Tell the organization owner in-app (SPEC-011).
    if let Some(organization) = crate::models::Organization::find(organization_id).await? {
        crate::actions::notify::notify_user(
            organization.owner_id,
            Some(organization_id),
            "New member joined",
            &format!("{} accepted the invitation to {}.", user.email, organization.name),
        )
        .await?;
    }

    Ok(Json(serde_json::json!({
        "organization_id": organization_id,
        "role": role,
    })))
}
