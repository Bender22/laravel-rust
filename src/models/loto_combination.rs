use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct LotoCombination {
    pub id: i64,
    pub user_id: Option<u64>,
    pub number_1: i32,
    pub number_2: i32,
    pub number_3: i32,
    pub number_4: i32,
    pub number_5: i32,
    pub number_6: i32,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
