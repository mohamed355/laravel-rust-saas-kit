//! Data export for a data subject (SPEC-031).

use laravel::db;
use laravel::model::create;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde_json::{Value, json};

#[cfg(feature = "pro")]
use laravel::feature::HasFeatures;

#[cfg(feature = "pro")]
use crate::models::{
    AiConversation, ApiKey, AppNotification, NotificationPreference, Organization, OrganizationInvitation,
    OrganizationMembership, StoredFile, WebhookEndpoint,
};
use crate::models::{AuditLog, ConsentRecord, DataExport, LegalAcceptance, Project, User, UserPreference};

use crate::config::privacy::Privacy;
use crate::jobs::generate_data_export::GenerateDataExport;

/// The user's export that is still within its retention window. A user has
/// one at a time.
pub async fn live(user_id: i64) -> laravel::Result<Option<DataExport>> {
    DataExport::query()
        .filter(DataExport::user_id.eq(user_id))
        .filter(DataExport::expires_at.gt(laravel::now().timestamp()))
        .first()
        .await
}

/// Queues the generation of a new export for a user. Ask [`live`] first.
pub async fn start(user: &User) -> laravel::Result<DataExport> {
    let retention_days = laravel::config().section::<Privacy>().data_export_retention_days;
    let export = create!(DataExport {
        user,
        expires_at: laravel::now().plus(retention_days.days()),
    })
    .await?;

    GenerateDataExport { export_id: export.id }.dispatch().await?;

    Ok(export)
}

/// Everything the application holds about one user, one key per data set.
///
/// Only the fields written here leave the database: no password hash, MFA
/// secret, recovery code, API token, storage key or signing secret is ever
/// included. A module that adds personal data adds its set to this function.
/// A row of an organization leaves only while the user is a member of it
/// (BR-003); a personal row always does.
pub async fn collect(user: &User) -> laravel::Result<Value> {
    let member_of = member_organization_ids(user.id).await?;

    #[cfg_attr(not(feature = "pro"), allow(unused_mut))]
    let mut export = json!({
        "account": {
            "id": user.id,
            "name": user.name,
            "email": user.email,
            "email_verified_at": user.email_verified_at,
            "pending_email": user.pending_email,
            "deletion_requested_at": user.deletion_requested_at,
            "created_at": user.created_at,
            "mfa_enabled": user.mfa_enabled,
            "is_platform_admin": user.is_platform_admin,
        },
        "legal_acceptances": legal_acceptances(user).await?,
        "consents": consents(user).await?,
        "preferences": preferences(user).await?,
        "projects": projects(user, &member_of).await?,
        "sessions": sessions(user).await?,
        "audit_log": audit_log(user, &member_of).await?,
        "data_exports": data_exports(user).await?,
    });

    #[cfg(feature = "pro")]
    add_organization_sets(&mut export, user, &member_of).await?;

    Ok(export)
}

/// Whether a row scoped to an organization leaves with the user: a personal
/// row always, an organization's row while the user belongs to it (BR-003).
fn in_scope(organization_id: Option<i64>, member_of: &[i64]) -> bool {
    organization_id.is_none_or(|id| member_of.contains(&id))
}

/// The organizations the user belongs to right now.
#[cfg(feature = "pro")]
async fn member_organization_ids(user_id: i64) -> laravel::Result<Vec<i64>> {
    Ok(OrganizationMembership::query()
        .filter(OrganizationMembership::user_id.eq(user_id))
        .get()
        .await?
        .into_iter()
        .map(|membership| membership.organization_id)
        .collect())
}

/// The Community edition has no organizations.
#[cfg(not(feature = "pro"))]
async fn member_organization_ids(_: i64) -> laravel::Result<Vec<i64>> {
    Ok(Vec::new())
}

async fn legal_acceptances(user: &User) -> laravel::Result<Value> {
    let rows = LegalAcceptance::query()
        .filter(LegalAcceptance::user_id.eq(user.id))
        .order_by(LegalAcceptance::id.asc())
        .get()
        .await?;

    Ok(json!(
        rows.iter()
            .map(|row| json!({
                "document": row.document,
                "version": row.version,
                "accepted_at": row.created_at,
            }))
            .collect::<Vec<_>>()
    ))
}

async fn consents(user: &User) -> laravel::Result<Value> {
    let rows = ConsentRecord::query()
        .filter(ConsentRecord::user_id.eq(user.id))
        .order_by(ConsentRecord::id.asc())
        .get()
        .await?;

    Ok(json!(
        rows.iter()
            .map(|row| json!({
                "purpose": row.purpose,
                "granted": row.granted,
                "source": row.source,
                "policy_version": row.policy_version,
                "user_agent": row.user_agent,
                "recorded_at": row.created_at,
            }))
            .collect::<Vec<_>>()
    ))
}

async fn preferences(user: &User) -> laravel::Result<Value> {
    let rows = UserPreference::query()
        .filter(UserPreference::user_id.eq(user.id))
        .get()
        .await?;

    Ok(json!(
        rows.iter()
            .map(|row| json!({ "locale": row.locale, "timezone": row.timezone }))
            .collect::<Vec<_>>()
    ))
}

async fn projects(user: &User, member_of: &[i64]) -> laravel::Result<Value> {
    let rows: Vec<Project> = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::id.asc())
        .get()
        .await?
        .into_iter()
        .filter(|row| in_scope(row.organization_id, member_of))
        .collect();

    Ok(json!(
        rows.iter()
            .map(|row| json!({
                "id": row.id,
                "organization_id": row.organization_id,
                "name": row.name,
                "description": row.description,
                "status": row.status,
                "created_at": row.created_at,
            }))
            .collect::<Vec<_>>()
    ))
}

async fn data_exports(user: &User) -> laravel::Result<Value> {
    let rows = DataExport::query()
        .filter(DataExport::user_id.eq(user.id))
        .order_by(DataExport::id.asc())
        .get()
        .await?;

    Ok(json!(
        rows.iter()
            .map(|row| json!({ "requested_at": row.created_at, "expires_at": row.expires_at }))
            .collect::<Vec<_>>()
    ))
}

async fn sessions(user: &User) -> laravel::Result<Value> {
    let user_id = user.id;
    let rows = db::query!("SELECT ip_address, user_agent, last_activity FROM sessions WHERE user_id = {user_id}")
        .select()
        .await?;

    rows.iter()
        .map(|row| {
            Ok(json!({
                "ip_address": row.try_get::<Option<String>>("ip_address")?,
                "user_agent": row.try_get::<Option<String>>("user_agent")?,
                "last_activity": row.try_get::<Option<Timestamp>>("last_activity")?,
            }))
        })
        .collect()
}

async fn audit_log(user: &User, member_of: &[i64]) -> laravel::Result<Value> {
    let rows: Vec<AuditLog> = AuditLog::query()
        .filter(AuditLog::user_id.eq(user.id))
        .order_by(AuditLog::id.asc())
        .get()
        .await?
        .into_iter()
        .filter(|row| in_scope(row.organization_id, member_of))
        .collect();

    Ok(json!(
        rows.iter()
            .map(|row| json!({
                "action": row.action,
                "resource_type": row.resource_type,
                "resource_id": row.resource_id,
                "organization_id": row.organization_id,
                "recorded_at": row.created_at,
            }))
            .collect::<Vec<_>>()
    ))
}

#[cfg(feature = "pro")]
async fn add_organization_sets(export: &mut Value, user: &User, member_of: &[i64]) -> laravel::Result<()> {
    let memberships = OrganizationMembership::query()
        .filter(OrganizationMembership::user_id.eq(user.id))
        .get()
        .await?;

    let mut memberships_json = Vec::new();
    for membership in memberships {
        if let Some(organization) = Organization::find(membership.organization_id).await? {
            memberships_json.push(json!({
                "name": organization.name,
                "slug": organization.slug,
                "role": membership.role,
                "member_since": membership.created_at,
            }));
        }
    }
    export["memberships"] = json!(memberships_json);

    let owned = Organization::query()
        .filter(Organization::owner_id.eq(user.id))
        .get()
        .await?;
    export["owned_organizations"] = json!(
        owned
            .iter()
            .map(|organization| json!({ "name": organization.name, "slug": organization.slug }))
            .collect::<Vec<_>>()
    );

    let files: Vec<StoredFile> = StoredFile::query()
        .filter(StoredFile::user_id.eq(user.id))
        .get()
        .await?
        .into_iter()
        .filter(|file| in_scope(Some(file.organization_id), member_of))
        .collect();
    export["files"] = json!(
        files
            .iter()
            .map(|file| json!({
                "organization_id": file.organization_id,
                "name": file.name,
                "size_bytes": file.size_bytes,
                "content_type": file.content_type,
                "created_at": file.created_at,
            }))
            .collect::<Vec<_>>()
    );

    let endpoints: Vec<WebhookEndpoint> = WebhookEndpoint::query()
        .filter(WebhookEndpoint::user_id.eq(user.id))
        .get()
        .await?
        .into_iter()
        .filter(|endpoint| in_scope(Some(endpoint.organization_id), member_of))
        .collect();
    export["webhook_endpoints"] = json!(
        endpoints
            .iter()
            .map(|endpoint| json!({
                "organization_id": endpoint.organization_id,
                "url": endpoint.url,
                "events": endpoint.events,
                "created_at": endpoint.created_at,
            }))
            .collect::<Vec<_>>()
    );

    let keys: Vec<ApiKey> = ApiKey::query()
        .filter(ApiKey::user_id.eq(user.id))
        .get()
        .await?
        .into_iter()
        .filter(|key| in_scope(Some(key.organization_id), member_of))
        .collect();
    export["api_keys"] = json!(
        keys.iter()
            .map(|key| json!({
                "organization_id": key.organization_id,
                "name": key.name,
                "scopes": key.scopes,
                "expires_at": key.expires_at,
                "last_used_at": key.last_used_at,
                "created_at": key.created_at,
            }))
            .collect::<Vec<_>>()
    );

    let notifications: Vec<AppNotification> = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id))
        .order_by(AppNotification::id.asc())
        .get()
        .await?
        .into_iter()
        .filter(|notification| in_scope(notification.organization_id, member_of))
        .collect();
    export["notifications"] = json!(
        notifications
            .iter()
            .map(|notification| json!({
                "title": notification.title,
                "body": notification.body,
                "category": notification.category,
                "read_at": notification.read_at,
                "created_at": notification.created_at,
            }))
            .collect::<Vec<_>>()
    );

    let preferences = NotificationPreference::query()
        .filter(NotificationPreference::user_id.eq(user.id))
        .get()
        .await?;
    export["notification_preferences"] = json!(preferences
        .iter()
        .map(|preference| json!({ "category": preference.category, "in_app": preference.in_app, "mail": preference.mail }))
        .collect::<Vec<_>>());

    let conversations: Vec<AiConversation> = AiConversation::query()
        .filter(AiConversation::user_id.eq(user.id))
        .with(AiConversation::messages)
        .get()
        .await?
        .into_iter()
        .filter(|conversation| in_scope(Some(conversation.organization_id), member_of))
        .collect();
    export["ai_conversations"] = json!(
        conversations
            .iter()
            .map(|conversation| json!({
                "title": conversation.title,
                "created_at": conversation.created_at,
                "messages": conversation.messages.iter().map(|message| json!({
                    "role": message.role,
                    "content": message.content,
                    "tokens": message.tokens,
                    "created_at": message.created_at,
                })).collect::<Vec<_>>(),
            }))
            .collect::<Vec<_>>()
    );

    let invitations = OrganizationInvitation::query()
        .filter(OrganizationInvitation::email.eq(user.email.as_str()))
        .filter(OrganizationInvitation::accepted_at.is_null())
        .get()
        .await?;
    let mut invitations_json = Vec::new();
    for invitation in invitations {
        if let Some(organization) = Organization::find(invitation.organization_id).await? {
            invitations_json.push(json!({
                "organization": organization.name,
                "role": invitation.role,
                "expires_at": invitation.expires_at,
            }));
        }
    }
    export["pending_invitations"] = json!(invitations_json);

    // The rollout flags in effect for the user: the ones an operator stored and the defaults.
    export["feature_flags"] = json!(user.features().all().await?);

    Ok(())
}
