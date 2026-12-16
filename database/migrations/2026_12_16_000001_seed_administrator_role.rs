use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("INSERT INTO roles (name, slug, can_home, can_tasks, can_loto, can_add_loto, can_delete_loto, can_salary, created_at, updated_at) VALUES ('Administrador', 'admin', TRUE, TRUE, TRUE, TRUE, TRUE, TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)")
        .statement()
        .await?;

    Ok(())
}
