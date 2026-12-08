use app::models::{Category, Expense};
use laravel::testing::prelude::*;

#[laravel::test]
async fn expenses_index_renders(app: Application) {
    app.get("/expenses").await.assert_ok();
}

#[laravel::test]
async fn an_expense_can_be_created(app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    let category_id = category.id.to_string();

    app.post("/expenses")
        .form([
            ("category_id", category_id.as_str()),
            ("title", "Lunch"),
            ("amount", "15000"),
            ("spent_at", "2024-06-01T12:00:00Z"),
            ("notes", "Lunch with friends"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "expenses",
        json!({
            "category_id": category.id,
            "title": "Lunch",
            "amount": 15000,
            "notes": "Lunch with friends",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn expense_validation_rejects_invalid_input(app: Application) -> laravel::Result<()> {
    app.post("/expenses")
        .form([
            ("category_id", ""),
            ("title", ""),
            ("amount", ""),
            ("spent_at", ""),
            ("notes", ""),
        ])
        .await
        .assert_invalid(&["category_id", "title", "amount", "spent_at"]);

    app.post("/expenses")
        .form([
            ("category_id", "999999"),
            ("title", "Lunch"),
            ("amount", "0"),
            ("spent_at", "2024-06-01T12:00:00Z"),
        ])
        .await
        .assert_invalid(&["category_id", "amount"]);

    Ok(())
}

#[laravel::test]
async fn an_expense_can_be_updated(app: Application) -> laravel::Result<()> {
    let expense = Expense::factory().create().await?;
    let category_id = expense.category_id.to_string();

    app.patch(format!("/expenses/{}", expense.id))
        .form([
            ("category_id", category_id.as_str()),
            ("title", "Updated Title"),
            ("amount", "20000"),
            ("spent_at", "2024-06-02T12:00:00Z"),
            ("notes", "Updated notes"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "expenses",
        json!({
            "id": expense.id,
            "title": "Updated Title",
            "amount": 20000,
            "notes": "Updated notes",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_expense_can_be_deleted(app: Application) -> laravel::Result<()> {
    let expense = Expense::factory().create().await?;

    app.delete(format!("/expenses/{}", expense.id)).await.assert_redirect();

    app.assert_database_missing(
        "expenses",
        json!({
            "id": expense.id,
        }),
    )
    .await;

    Ok(())
}
