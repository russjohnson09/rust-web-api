use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::Queue,
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    db::{self, truncate_table},
    environment::Environment,
    task::Tasks,
    Result,
};
use migration::Migrator;
use std::path::Path;

use crate::{
    controllers,
    models::_entities::{scores, users},
};

pub struct App;
#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA")
                .or(option_env!("GITHUB_SHA"))
                .unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    async fn initializers(ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        send_startup_notification(ctx).await;
        Ok(vec![])
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes()
            .add_route(controllers::pages::routes())
            .add_route(controllers::status::routes())
            .add_route(controllers::scores::routes())
            .add_route(controllers::auth::routes())
    }

    async fn after_routes(router: axum::Router, _ctx: &AppContext) -> Result<axum::Router> {
        use utoipa::OpenApi;
        Ok(router.merge(
            utoipa_swagger_ui::SwaggerUi::new("/api-docs")
                .url("/api-docs/openapi.json", crate::docs::ApiDoc::openapi()),
        ))
    }

    async fn connect_workers(_ctx: &AppContext, _queue: &Queue) -> Result<()> {
        Ok(())
    }

    fn register_tasks(_tasks: &mut Tasks) {}

    async fn truncate(ctx: &AppContext) -> Result<()> {
        truncate_table(&ctx.db, scores::Entity).await?;
        truncate_table(&ctx.db, users::Entity).await?;
        Ok(())
    }

    async fn seed(ctx: &AppContext, base: &Path) -> Result<()> {
        db::seed::<users::ActiveModel>(&ctx.db, &base.join("users.yaml").display().to_string())
            .await?;
        Ok(())
    }
}

/// Opt-in smoke check for SMTP wiring: when
/// `NOTIFY_RUST_APP_STARTUP_EMAIL` is set, its value is the recipient of
/// a one-shot startup email. Failures are logged, never fatal.
async fn send_startup_notification(ctx: &AppContext) {
    let Ok(to) = std::env::var("NOTIFY_RUST_APP_STARTUP_EMAIL") else {
        return;
    };
    if to.is_empty() {
        return;
    }
    let text = format!("rust-web-api started (environment: {:?})", ctx.environment);
    match crate::mailers::send(
        ctx,
        &loco_rs::mailer::Email {
            to: to.clone(),
            subject: "rust-web-api startup".to_string(),
            text: text.clone(),
            html: format!("<p>{text}</p>"),
            ..Default::default()
        },
    )
    .await
    {
        Ok(()) => tracing::info!(to, "startup notification email sent"),
        Err(e) => tracing::error!(to, error = %e, "startup notification email failed"),
    }
}
