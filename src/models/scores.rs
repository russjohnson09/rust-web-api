use loco_rs::prelude::*;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

pub use super::_entities::scores::{self, ActiveModel, Entity, Model};

#[derive(Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub struct ScoreParams {
    pub player: String,
    pub score: i32,
}

#[derive(Debug, Validate, Deserialize)]
pub struct Validator {
    #[validate(length(min = 1, message = "Player must not be empty."))]
    pub player: String,
}

impl Validatable for ActiveModel {
    fn validator(&self) -> Box<dyn Validate> {
        Box::new(Validator {
            player: self.player.as_ref().to_owned(),
        })
    }
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        self.validate()?;
        let mut this = self;
        let now = chrono::Utc::now().into();
        if insert {
            this.created_at = ActiveValue::Set(now);
        }
        this.updated_at = ActiveValue::Set(now);
        Ok(this)
    }
}

impl Model {
    /// Highest scores first, capped at `limit` rows.
    pub async fn top(db: &DatabaseConnection, limit: u64) -> ModelResult<Vec<Self>> {
        scores::Entity::find()
            .order_by_desc(scores::Column::Score)
            .limit(limit)
            .all(db)
            .await
            .map_err(Into::into)
    }

    /// Insert a score from request params. Validation failures surface
    /// as ModelError::Validation (400), not a DbErr (500).
    pub async fn create_from(db: &DatabaseConnection, params: &ScoreParams) -> ModelResult<Self> {
        let item = scores::ActiveModel {
            player: ActiveValue::Set(params.player.clone()),
            score: ActiveValue::Set(params.score),
            ..Default::default()
        };
        item.validate().map_err(ModelError::from)?;
        item.insert(db).await.map_err(Into::into)
    }
}
