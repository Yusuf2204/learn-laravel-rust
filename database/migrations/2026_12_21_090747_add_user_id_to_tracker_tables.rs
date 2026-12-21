use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for table_name in ["categories", "expenses", "subscriptions"] {
        tx.schema()
            .alter(table_name, |table| {
                table.foreign_id("user_id").constrained().cascade_on_delete();
                table.index(["user_id"]);
            })
            .await?;
    }

    Ok(())
}
