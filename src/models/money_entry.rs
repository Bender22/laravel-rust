use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct MoneyEntry {
    pub id: u64,
    pub user_id: u64,
    pub entry_type: String,
    pub category: String,
    pub description: Option<String>,
    pub amount_cents: i64,
    pub entry_date: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
