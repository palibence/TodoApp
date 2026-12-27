use chrono::{DateTime, Utc};
use garde::Validate;
use serde::{Deserialize, Deserializer, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(Debug, Default)]
pub enum DescriptionUpdate {
    #[default]
    Missing,
    Null,
    Value(String),
}

impl<'de> Deserialize<'de> for DescriptionUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<String>::deserialize(deserializer).map(|value| match value {
            Some(value) => DescriptionUpdate::Value(value),
            None => DescriptionUpdate::Null,
        })
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateTodoRequest {
    #[garde(length(min = 1, max = 32))]
    pub title: String,
    #[garde(skip)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateTodoRequest {
    #[garde(length(min = 1, max = 32))]
    pub title: Option<String>,
    #[serde(default)]
    #[garde(skip)]
    pub description: DescriptionUpdate,
    #[garde(skip)]
    pub completed: Option<bool>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct TodoResponse {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
