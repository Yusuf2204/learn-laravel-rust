use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscriptions", |table| {
            table.id();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.string("name");
            table.big_integer("amount");
            table.string("billing_cycle");
            table.date("next_billing_date");
            table.string("status");
            table.text("notes").nullable();
            table.timestamps();
            table.index(["status", "next_billing_date"]);
        })
        .await
}
