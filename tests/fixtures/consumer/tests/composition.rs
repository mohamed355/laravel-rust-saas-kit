use laravel::model::create;
use laravel::testing::prelude::*;
use saas_kit::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY;
use saas_kit::models::{OrganizationMembership, Project, User};

fn host() -> Application {
    example_host::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
        .create()
}

#[laravel::test(app = host)]
async fn host_and_kit_share_the_guard_and_permissions(app: Application) -> laravel::Result<()> {
    app.get("/host").await.assert_redirect_to("/login");
    let owner = User::factory().create().await?;
    let viewer = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let org = saas_kit::actions::tenancy::ensure_initial_organization(&owner).await?;
    create!(OrganizationMembership {
        organization: &org,
        user: &viewer,
        role: "viewer"
    })
    .await?;
    let session = json!({ ACTIVE_ORGANIZATION_KEY: org.id, "mfa.verified": true });
    app.get("/host")
        .acting_as(&owner)
        .with_session(session.clone())
        .await
        .assert_ok()
        .assert_see(&org.slug);
    app.get("/host")
        .acting_as(&outsider)
        .with_session(session.clone())
        .await
        .assert_forbidden();
    app.post("/projects")
        .acting_as(&owner)
        .with_session(session.clone())
        .json(json!({"name":"Allowed"}))
        .await
        .assert_redirect();
    app.get("/projects")
        .acting_as(&owner)
        .with_session(session.clone())
        .await
        .assert_ok()
        .assert_see("Allowed");
    for user in [&viewer, &outsider] {
        app.post("/projects")
            .acting_as(user)
            .with_session(session.clone())
            .json(json!({"name":"Denied"}))
            .await
            .assert_forbidden();
    }
    let projects = Project::query()
        .filter(Project::organization_id.eq(org.id))
        .get()
        .await?;
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].name, "Allowed");
    assert_eq!(projects[0].user_id, owner.id);
    Ok(())
}

#[laravel::test(app = host)]
async fn missing_guard_fails_at_boot() {
    let error = laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(saas_kit::SaaSKitProvider);
        })
        .create()
        .boot()
        .await
        .expect_err("missing guard")
        .to_string();
    assert!(error.contains("configure_auth"), "{error}");
}

#[laravel::test(app = host)]
async fn host_inherits_kit_registrations(app: Application) {
    let privacy = app.config().section::<saas_kit::config::privacy::Privacy>();
    assert_eq!(privacy.account_deletion_grace_days, 14);

    app.command("inspire").await.assert_successful();
}
