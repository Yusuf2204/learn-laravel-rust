use app::models::{Category, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn categories_index_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/categories").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_category_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/categories")
        .acting_as(&user)
        .form([("name", "Food"), ("slug", "food"), ("color", "#3b82f6")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "categories",
        json!({
            "user_id": user.id,
            "name": "Food",
            "slug": "food",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn category_validation_rejects_empty_and_duplicate_slug(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/categories")
        .acting_as(&user)
        .form([("name", ""), ("slug", "")])
        .await
        .assert_invalid(&["name", "slug"]);

    let existing = Category::factory().for_(Category::user, &user).create().await?;

    app.post("/categories")
        .acting_as(&user)
        .form([("name", "Duplicate"), ("slug", existing.slug.as_str())])
        .await
        .assert_invalid(&["slug"]);

    Ok(())
}

#[laravel::test]
async fn a_category_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = Category::factory().for_(Category::user, &user).create().await?;

    app.delete(format!("/categories/{}", category.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_database_missing("categories", json!({ "id": category.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_another_users_category(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let category = Category::factory().for_(Category::user, &owner).create().await?;

    app.delete(format!("/categories/{}", category.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.assert_database_has("categories", json!({ "id": category.id }))
        .await;

    Ok(())
}
