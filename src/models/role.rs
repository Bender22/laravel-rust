use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Role {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub can_home: bool,
    pub can_tasks: bool,
    pub can_loto: bool,
    pub can_add_loto: bool,
    pub can_delete_loto: bool,
    pub can_salary: bool,
    pub can_money: bool,
    pub can_manage_accounts: bool,
    pub can_manage_settings: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
