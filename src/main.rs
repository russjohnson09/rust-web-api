use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tokio::{net::TcpListener, sync::Mutex};

#[derive(Clone)]
struct AppState {
    db: Arc<Mutex<libsql::Connection>>,
}

#[derive(Serialize, Deserialize)]
struct Score {
    player: String,
    score: i64,
}

const BUILD_TIME: &str = match option_env!("BUILD_TIME") {
    Some(t) => t,
    None => "dev-build",
};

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

struct ApiError(libsql::Error);

impl From<libsql::Error> for ApiError {
    fn from(e: libsql::Error) -> Self {
        ApiError(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::INTERNAL_SERVER_ERROR, self.0.to_string()).into_response()
    }
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

async fn status() -> Json<Status> {
    Json(Status {
        status: "ok",
        build_time: BUILD_TIME,
        git_sha: std::env::var("RENDER_GIT_COMMIT").unwrap_or_else(|_| "unknown".into()),
    })
}

async fn root() -> &'static str {
    "rust-web-api\n"
}

async fn list_scores(State(state): State<AppState>) -> Result<Json<Vec<Score>>, ApiError> {
    let conn = state.db.lock().await;
    let mut rows = conn
        .query("SELECT player, score FROM scores ORDER BY score DESC LIMIT 10", ())
        .await?;

    let mut scores = Vec::new();
    while let Some(row) = rows.next().await? {
        scores.push(Score {
            player: row.get(0)?,
            score: row.get(1)?,
        });
    }
    Ok(Json(scores))
}

async fn submit_score(
    State(state): State<AppState>,
    Json(score): Json<Score>,
) -> Result<(StatusCode, Json<Score>), ApiError> {
    let conn = state.db.lock().await;
    conn.execute(
        "INSERT INTO scores (player, score) VALUES (?1, ?2)",
        (score.player.clone(), score.score),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(score)))
}

fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/status", get(status))
        .route("/api/scores", get(list_scores).post(submit_score))
        .with_state(state)
}

async fn connect() -> libsql::Result<libsql::Connection> {
    let db = match (std::env::var("TURSO_DATABASE_URL"), std::env::var("TURSO_AUTH_TOKEN")) {
        (Ok(url), Ok(token)) => libsql::Builder::new_remote(url, token).build().await?,
        _ => libsql::Builder::new_local("local.db").build().await?,
    };
    let conn = db.connect()?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS scores (
            id     INTEGER PRIMARY KEY,
            player TEXT NOT NULL,
            score  INTEGER NOT NULL
        )",
        (),
    )
    .await?;
    Ok(conn)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    // Bind first so the platform health check sees the port immediately.
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let listener = TcpListener::bind(("0.0.0.0", port)).await?;

    let conn = connect().await?;
    tracing::info!("listening on {}", listener.local_addr()?);
    axum::serve(listener, app(AppState { db: Arc::new(Mutex::new(conn)) })).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::Request,
    };
    use tower::ServiceExt;

    async fn test_app() -> Router {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("rwapi-{}-{}", std::process::id(), nanos));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.db");
        let db = libsql::Builder::new_local(path).build().await.unwrap();
        let conn = db.connect().unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scores (
                id     INTEGER PRIMARY KEY,
                player TEXT NOT NULL,
                score  INTEGER NOT NULL
            )",
            (),
        )
        .await
        .unwrap();
        app(AppState { db: Arc::new(Mutex::new(conn)) })
    }

    #[tokio::test]
    async fn health_returns_ok_json() {
        let res = test_app()
            .await
            .oneshot(Request::get("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::OK);
        let body = to_bytes(res.into_body(), 1024).await.unwrap();
        assert_eq!(body.as_ref(), br#"{"status":"ok"}"#);
    }

    #[tokio::test]
    async fn post_then_list_scores() {
        let app = test_app().await;

        let res = app
            .clone()
            .oneshot(
                Request::post("/api/scores")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"player":"mega","score":9000}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        let res = app
            .oneshot(Request::get("/api/scores").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = to_bytes(res.into_body(), 4096).await.unwrap();
        assert!(String::from_utf8_lossy(&body).contains("\"mega\""));
    }

    #[tokio::test]
    async fn unknown_route_returns_404() {
        let res = test_app()
            .await
            .oneshot(Request::get("/nope").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
}
