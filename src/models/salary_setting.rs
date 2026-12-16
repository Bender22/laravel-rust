use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct SalarySetting {
    pub id: u64,
    pub user_id: u64,
    pub hourly_rate_cents: i64,
    pub overtime_rate_cents: i64,
    pub holiday_rate_cents: i64,
    pub holiday_overtime_rate_cents: i64,
    pub regular_daily_minutes: i32,
    pub autonomous_community: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
