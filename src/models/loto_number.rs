use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct LotoNumber {
    pub id: i64,
    pub position: i32,
    pub number: i32,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
