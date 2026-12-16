use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name").unique();
            table.string("slug").unique();
            table.boolean("can_home").default(true);
            table.boolean("can_tasks").default(false);
            table.boolean("can_loto").default(false);
            table.boolean("can_add_loto").default(false);
            table.boolean("can_delete_loto").default(false);
            table.timestamps();
        })
        .await?;

    db::query!("INSERT INTO roles (name, slug, can_home, can_tasks, can_loto, can_add_loto, can_delete_loto, created_at, updated_at) VALUES ('Acceso completo', 'user', TRUE, TRUE, TRUE, TRUE, TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), ('Inicio y Loto', 'loto_viewer', TRUE, FALSE, TRUE, TRUE, FALSE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)")
        .insert()
        .await?;

    Ok(())
}
