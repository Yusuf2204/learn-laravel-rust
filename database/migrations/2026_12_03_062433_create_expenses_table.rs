use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("expenses", |table| {
            table.id();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.string("title");
            table.big_integer("amount");
            table.timestamp("spent_at");
            table.text("notes").nullable();
            table.timestamps();

            table.index(["category_id", "spent_at"]);
        })
        .await
}
