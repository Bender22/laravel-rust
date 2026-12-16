use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("loto_combinations", |table| {
            table.id();
            table.integer("number_1");
            table.integer("number_2");
            table.integer("number_3");
            table.integer("number_4");
            table.integer("number_5");
            table.integer("number_6");
            table.timestamp("deleted_at").nullable();
            table.timestamps();
        })
        .await?;

    db::query!("INSERT INTO loto_combinations (number_1, number_2, number_3, number_4, number_5, number_6, deleted_at, created_at, updated_at) SELECT MAX(CASE WHEN position = 1 THEN number END), MAX(CASE WHEN position = 2 THEN number END), MAX(CASE WHEN position = 3 THEN number END), MAX(CASE WHEN position = 4 THEN number END), MAX(CASE WHEN position = 5 THEN number END), MAX(CASE WHEN position = 6 THEN number END), NULL, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP FROM loto_numbers WHERE deleted_at IS NULL HAVING COUNT(*) = 6")
        .insert()
        .await?;

    Ok(())
}
