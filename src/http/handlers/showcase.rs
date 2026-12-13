use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

#[cfg(feature = "pro")]
use crate::features;
use crate::models::User;
use crate::support::catalog;

/// Public showcase of every framework capability, grouped by edition,
/// with honest status (available only when implemented + tested).
pub async fn features_page(auth: Auth<User>) -> laravel::Result<Page> {
    let capabilities = catalog::catalog();

    // Live framework demo: resolve native feature flags for the visitor.
    #[cfg(feature = "pro")]
    let flag_states = match auth.user().await? {
        Some(user) => Some(json!({
            "early_access": user.features().active(features::early_access).await?,
            "beta_workflows": user.features().active(features::beta_workflows).await?,
        })),
        None => None,
    };
    #[cfg(not(feature = "pro"))]
    let flag_states: Option<serde_json::Value> = {
        let _ = auth.user().await?;
        None
    };

    Ok(inertia::render("Features", props! { capabilities, flag_states }))
}

/// Documentation topics, mirrored by `resources/js/docs/registry.tsx`.
/// The backend owns slug validation so unknown docs URLs are real 404s,
/// never empty pages.
pub fn docs_topics() -> Vec<serde_json::Value> {
    [
        ("getting-started", "Getting Started", "Getting Started"),
        ("start-here", "Getting Started", "Start Here (No Experience Needed)"),
        ("tutorial-first-app", "Getting Started", "Tutorial: Your First App"),
        (
            "tutorial-team-and-billing",
            "Getting Started",
            "Tutorial: Team & Billing",
        ),
        (
            "tutorial-integrate-and-ship",
            "Getting Started",
            "Tutorial: Integrate & Ship",
        ),
        ("guide-authentication", "Guides", "Guide: Authentication & Sessions"),
        ("guide-tenancy-rbac", "Guides", "Guide: Multi-Tenancy & RBAC"),
        ("guide-billing", "Guides", "Guide: Billing with Stripe & Asaas"),
        ("guide-workflows", "Guides", "Guide: Durable Workflows"),
        ("guide-files", "Guides", "Guide: Files & Signed Downloads"),
        ("guide-ai-gateway", "Guides", "Guide: AI Gateway & Metering"),
        ("ai-and-agents-overview", "AI & Agents", "AI & Agents: Overview"),
        ("skills-catalog", "AI & Agents", "The Skills Catalog"),
        ("agents-workflow", "AI & Agents", "How Agents Work in This Repo"),
        ("ai-gateway-for-agents", "AI & Agents", "AI Gateway for External Agents"),
        ("architecture", "Core Concepts", "Architecture"),
        ("identity-and-sessions", "Core Concepts", "Identity & Sessions"),
        ("tenancy-and-rbac", "Core Concepts", "Tenancy, Organizations & RBAC"),
        ("data-and-upgrade", "Core Concepts", "Data Model & Upgrade Path"),
        ("billing-and-plans", "Commerce", "Billing, Plans & Subscriptions"),
        ("entitlements-and-metering", "Commerce", "Entitlements & Usage Metering"),
        ("workflows-and-queues", "Operations", "Workflows, Queues & Scheduler"),
        ("notifications", "Operations", "Notifications"),
        ("files-and-storage", "Operations", "Files & Storage"),
        ("admin-and-audit", "Operations", "Admin Console & Audit Trail"),
        ("privacy-and-data-protection", "Operations", "Privacy & Data Protection"),
        ("deployment-and-security", "Operations", "Deployment & Security"),
        ("public-api", "Reference", "Public API"),
        ("saas-kit-cli", "Reference", "saas-kit CLI"),
        ("testing", "Reference", "Testing"),
        (
            "getting-the-kit",
            "Getting Started",
            "Getting the Kit (Clone & Quickstart)",
        ),
        (
            "rust-api-reference",
            "Reference",
            "Rust API Reference (100% of the Code)",
        ),
        ("editions-and-roadmap", "Reference", "Editions, Licensing & Roadmap"),
    ]
    .iter()
    .map(|(slug, group, title)| json!({ "slug": slug, "group": group, "title": title }))
    .collect()
}

/// Docs index.
pub async fn docs_index() -> Page {
    let topics = docs_topics();
    inertia::render("Docs/Show", props! { topics, current => "getting-started" })
}

/// Docs show.
pub async fn docs_show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let topics = docs_topics();
    if !topics.iter().any(|t| t["slug"].as_str() == Some(slug.as_str())) {
        laravel::abort!(404);
    }

    Ok(inertia::render("Docs/Show", props! { topics, current => slug }))
}

/// Api capabilities.
pub async fn api_capabilities() -> Json<serde_json::Value> {
    Json(json!({ "capabilities": catalog::catalog() }))
}
