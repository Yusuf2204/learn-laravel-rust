use app::models::{Category, Expense, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn expenses_index_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/expenses").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn an_expense_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = Category::factory().for_(Category::user, &user).create().await?;
    let category_id = category.id.to_string();

    app.post("/expenses")
        .acting_as(&user)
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
            "user_id": user.id,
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
    let user = User::factory().create().await?;

    app.post("/expenses")
        .acting_as(&user)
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
        .acting_as(&user)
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
    let user = User::factory().create().await?;
    let expense = Expense::factory().recycle(&user).create().await?;
    let category_id = expense.category_id.to_string();

    app.patch(format!("/expenses/{}", expense.id))
        .acting_as(&user)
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
    let user = User::factory().create().await?;
    let expense = Expense::factory().recycle(&user).create().await?;

    app.delete(format!("/expenses/{}", expense.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_database_missing("expenses", json!({ "id": expense.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_modify_or_delete_another_users_expense(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let expense = Expense::factory().recycle(&owner).create().await?;
    let category_id = expense.category_id.to_string();

    app.patch(format!("/expenses/{}", expense.id))
        .acting_as(&other)
        .form([
            ("category_id", category_id.as_str()),
            ("title", "Hacked"),
            ("amount", "1"),
            ("spent_at", "2024-06-02T12:00:00Z"),
        ])
        .await
        .assert_forbidden();

    app.delete(format!("/expenses/{}", expense.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.assert_database_has("expenses", json!({ "id": expense.id })).await;

    Ok(())
}
