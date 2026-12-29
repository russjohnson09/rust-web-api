use crate::models::_entities::scores::Model;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ScoreResponse {
    pub id: i32,
    pub player: String,
    pub score: i32,
}

impl From<&Model> for ScoreResponse {
    fn from(m: &Model) -> Self {
        Self {
            id: m.id,
            player: m.player.clone(),
            score: m.score,
        }
    }
}
