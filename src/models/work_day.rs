use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct WorkDay {
    pub id: u64,
    pub user_id: u64,
    pub work_date: Date,
    pub worked_minutes: i32,
    pub started_at_minute: Option<i32>,
    pub ended_at_minute: Option<i32>,
    pub is_holiday: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
