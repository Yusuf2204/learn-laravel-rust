use app::models::Category;
use laravel::testing::prelude::*;

#[laravel::test]
async fn categories_index_renders(app: Application) {
    app.get("/categories").await.assert_ok();
}

#[laravel::test]
async fn a_category_can_be_created(app: Application) {
    app.post("/categories")
        .form([("name", "Food"), ("slug", "food"), ("color", "#3b82f6")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "categories",
        json!({
            "name": "Food",
            "slug": "food",
        }),
    )
    .await;
}

#[laravel::test]
async fn category_validation_rejects_empty_and_duplicate_slug(app: Application) -> laravel::Result<()> {
    app.post("/categories")
        .form([("name", ""), ("slug", "")])
        .await
        .assert_invalid(&["name", "slug"]);

    // Buat kategori let existing category
    let existing = Category::factory().create().await?;
    app.post("/categories")
        .form([("slug", existing.slug.as_str())])
        .await
        .assert_invalid(&["slug"]);

    Ok(())
}

#[laravel::test]
async fn a_category_can_be_deleted(app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;

    app.delete(format!("/categories/{}", category.id))
        .await
        .assert_redirect();

    app.assert_database_missing(
        "categories",
        json!({
            "id": category.id,
        }),
    )
    .await;

    Ok(())
}
