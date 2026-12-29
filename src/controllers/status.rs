use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

const BUILD_TIME: &str = match option_env!("BUILD_TIME") {
    Some(t) => t,
    None => "dev-build",
};

#[derive(Deserialize)]
struct AppSettings {
    #[serde(default = "default_git_sha")]
    git_sha: String,
}

fn default_git_sha() -> String {
    "unknown".into()
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct Health {
    status: &'static str,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct Status {
    status: &'static str,
    build_time: &'static str,
    git_sha: String,
}

#[debug_handler]
async fn root() -> Result<Response> {
    format::text("rust-web-api\n")
}

#[utoipa::path(
    get,
    path = "/health",
    responses((status = 200, description = "Liveness check", body = Health))
)]
#[debug_handler]
async fn health() -> Result<Response> {
    format::json(Health { status: "ok" })
}

#[utoipa::path(
    get,
    path = "/status",
    responses((status = 200, description = "Build identity of the running deploy", body = Status))
)]
#[debug_handler]
async fn status(State(ctx): State<AppContext>) -> Result<Response> {
    let git_sha = ctx
        .config
        .settings::<AppSettings>()
        .map(|s| s.git_sha)
        .unwrap_or_else(|_| "unknown".into());
    format::json(Status {
        status: "ok",
        build_time: BUILD_TIME,
        git_sha,
    })
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/", get(root))
        .add("/health", get(health))
        .add("/status", get(status))
}
