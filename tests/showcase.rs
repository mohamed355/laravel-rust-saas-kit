use laravel::testing::prelude::*;

#[laravel::test]
async fn features_and_docs_pages_render_for_guests(app: Application) {
    app.get("/features").await.assert_ok();
    app.get("/docs").await.assert_ok();
}

#[laravel::test]
async fn every_docs_topic_renders_and_unknown_slugs_are_404(app: Application) {
    for slug in [
        "getting-started",
        "start-here",
        "tutorial-first-app",
        "tutorial-team-and-billing",
        "tutorial-integrate-and-ship",
        "guide-authentication",
        "guide-tenancy-rbac",
        "guide-billing",
        "guide-workflows",
        "guide-files",
        "guide-ai-gateway",
        "ai-and-agents-overview",
        "skills-catalog",
        "agents-workflow",
        "ai-gateway-for-agents",
        "architecture",
        "identity-and-sessions",
        "tenancy-and-rbac",
        "data-and-upgrade",
        "billing-and-plans",
        "getting-the-kit",
        "entitlements-and-metering",
        "workflows-and-queues",
        "admin-and-audit",
        "privacy-and-data-protection",
        "notifications",
        "files-and-storage",
        "deployment-and-security",
        "public-api",
        "saas-kit-cli",
        "testing",
        "rust-api-reference",
        "editions-and-roadmap",
    ] {
        app.get(format!("/docs/{slug}")).await.assert_ok();
    }

    app.get("/docs/no-such-topic").await.assert_not_found();
}

#[laravel::test]
async fn capabilities_api_lists_every_capability_with_honest_status(app: Application) {
    app.get("/api/capabilities")
        .await
        .assert_ok()
        .assert_json_fragment(json!({ "name": "Durable Workflows", "status": "available" }))
        .assert_json_fragment(json!({ "name": "Payments (Stripe / Asaas)", "status": "available" }))
        .assert_json_fragment(json!({ "name": "Data Protection", "status": "available", "edition": "Community" }))
        .assert_json_fragment(json!({ "edition": "Community" }))
        .assert_json_fragment(json!({ "edition": "Pro" }));
}
