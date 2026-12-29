use crate::{
    models::scores::{Model, ScoreParams},
    views::scores::ScoreResponse,
};
use axum::http::StatusCode;
use loco_rs::prelude::*;

#[debug_handler]
async fn list(State(ctx): State<AppContext>) -> Result<Response> {
    let scores = Model::top(&ctx.db, 10).await?;
    format::json(scores.iter().map(ScoreResponse::from).collect::<Vec<_>>())
}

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
