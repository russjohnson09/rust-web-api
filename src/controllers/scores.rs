use crate::{
    models::scores::{Model, ScoreParams},
    views::scores::ScoreResponse,
};
use axum::http::StatusCode;
use loco_rs::prelude::*;

#[utoipa::path(
    get,
    path = "/api/scores",
    responses((status = 200, description = "Top 10 scores, descending", body = [ScoreResponse]))
)]
#[debug_handler]
async fn list(State(ctx): State<AppContext>) -> Result<Response> {
    let scores = Model::top(&ctx.db, 10).await?;
    format::json(scores.iter().map(ScoreResponse::from).collect::<Vec<_>>())
}

#[utoipa::path(
    post,
    path = "/api/scores",
    request_body = ScoreParams,
    responses(
        (status = 201, description = "Score stored", body = ScoreResponse),
        (status = 400, description = "Validation failed")
    )
)]
#[debug_handler]
async fn create(
    State(ctx): State<AppContext>,
    Json(params): Json<ScoreParams>,
) -> Result<Response> {
    let item = Model::create_from(&ctx.db, &params).await?;
    format::render()
        .status(StatusCode::CREATED)
        .json(ScoreResponse::from(&item))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("api/scores")
        .add("/", get(list).post(create))
}
