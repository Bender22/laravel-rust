use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Task {
    pub id: i64,
    pub user_id: Option<u64>,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
