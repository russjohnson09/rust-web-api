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

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

#[derive(Serialize)]
struct Status {
    status: &'static str,
    build_time: &'static str,
    git_sha: String,
}

#[debug_handler]
async fn root() -> Result<Response> {
    format::text("rust-web-api\n")
}

#[debug_handler]
async fn health() -> Result<Response> {
    format::json(Health { status: "ok" })
}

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
