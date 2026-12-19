use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("money_entries", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("entry_type");
            table.string("category");
            table.string("description").nullable();
            table.big_integer("amount_cents");
            table.date("entry_date");
            table.timestamps();
            table.index(["user_id", "entry_date"]);
        })
        .await
}
