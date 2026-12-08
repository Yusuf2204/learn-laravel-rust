use app::models::{Category, Subscription};
use laravel::testing::prelude::*;

#[laravel::test]
async fn subscription_index_renders(app: Application) {
    app.get("/subscriptions").await.assert_ok();
}

#[laravel::test]
async fn an_subscription_can_be_created(app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    let category_id = category.id.to_string();

    app.post("/subscriptions")
        .form([
            ("category_id", category_id.as_str()),
            ("name", "Netflix"),
            ("amount", "186000"),
            ("billing_cycle", "monthly"),
            ("next_billing_date", "2026-12-15"),
            ("status", "active"),
            ("notes", "Family plan"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "subscriptions",
        json!({
            "category_id": category.id,
            "name": "Netflix",
            "amount": "186000",
            "billing_cycle": "monthly",
            "next_billing_date": "2026-12-15",
            "status": "active",
            "notes": "Family plan"
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn subscription_validation_rejects_invalid_input(app: Application) -> laravel::Result<()> {
    app.post("/subscriptions")
        .form([
            ("category_id", "999999"),
            ("name", ""),
            ("amount", "0"),
            ("billing_cycle", "monthly"),
            ("next_billing_date", "2026-12-15"),
            ("status", "active"),
        ])
        .await
        .assert_invalid(&["category_id", "name", "amount"]);

    app.post("/subscriptions")
        .form([
            ("category_id", "999999"),
            ("name", ""),
            ("amount", "0"),
            ("billing_cycle", "monthly"),
            ("next_billing_date", "2026-12-15"),
            ("status", "active"),
        ])
        .await
        .assert_invalid(&["category_id", "amount"]);

    Ok(())
}

#[laravel::test]
async fn an_subscription_can_be_updated(app: Application) -> laravel::Result<()> {
    let subscription = Subscription::factory().create().await?;
    let category_id = subscription.category_id.to_string();

    app.patch(format!("/subscriptions/{}", subscription.id))
        .form([
            ("category_id", category_id.as_str()),
            ("name", "Netflix"),
            ("amount", "186000"),
            ("billing_cycle", "yearly"),
            ("next_billing_date", "2026-12-15"),
            ("status", "paused"),
            ("notes", "Family plan"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "subscriptions",
        json!({
            "id": subscription.id,
            "name": "Netflix",
            "amount": "186000",
            "billing_cycle": "yearly",
            "next_billing_date": "2026-12-15",
            "status": "paused",
            "notes": "Family plan"
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_subscription_can_be_deleted(app: Application) -> laravel::Result<()> {
    let subscription = Subscription::factory().create().await?;

    app.delete(format!("/subscriptions/{}", subscription.id))
        .await
        .assert_redirect();

    app.assert_database_missing(
        "subscriptions",
        json!({
            "id": subscription.id,
        }),
    )
    .await;

    Ok(())
}
