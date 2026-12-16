use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("salary_settings", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.integer("hourly_rate_cents");
            table.integer("overtime_rate_cents");
            table.integer("holiday_rate_cents");
            table.integer("holiday_overtime_rate_cents");
            table.integer("regular_daily_minutes").default(480);
            table.timestamps();
            table.unique(["user_id"]);
        })
        .await?;

    tx.schema()
        .create("work_days", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.date("work_date");
            table.integer("worked_minutes");
            table.boolean("is_holiday").default(false);
            table.timestamps();
            table.unique(["user_id", "work_date"]);
        })
        .await
}
