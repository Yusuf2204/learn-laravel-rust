use app::models::{Category, Subscription, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn subscription_index_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/subscriptions").acting_as(&user).await.assert_ok();
    app.get("/subscriptions?status=active")
        .acting_as(&user)
        .await
        .assert_ok();
    app.get("/subscriptions?status=invalid")
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn an_subscription_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = Category::factory().for_(Category::user, &user).create().await?;
    let category_id = category.id.to_string();

    app.post("/subscriptions")
        .acting_as(&user)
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
            "user_id": user.id,
            "category_id": category.id,
            "name": "Netflix",
            "amount": 186000,
            "billing_cycle": "monthly",
            "next_billing_date": "2026-12-15",
            "status": "active",
            "notes": "Family plan",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn subscription_validation_rejects_invalid_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/subscriptions")
        .acting_as(&user)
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

    Ok(())
}

#[laravel::test]
async fn an_subscription_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let subscription = Subscription::factory().recycle(&user).create().await?;
    let category_id = subscription.category_id.to_string();

    app.patch(format!("/subscriptions/{}", subscription.id))
        .acting_as(&user)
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
            "amount": 186000,
            "billing_cycle": "yearly",
            "next_billing_date": "2026-12-15",
            "status": "paused",
            "notes": "Family plan",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_subscription_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let subscription = Subscription::factory().recycle(&user).create().await?;

    app.delete(format!("/subscriptions/{}", subscription.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_database_missing("subscriptions", json!({ "id": subscription.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_modify_or_delete_another_users_subscription(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let subscription = Subscription::factory().recycle(&owner).create().await?;
    let category_id = subscription.category_id.to_string();

    app.patch(format!("/subscriptions/{}", subscription.id))
        .acting_as(&other)
        .form([
            ("category_id", category_id.as_str()),
            ("name", "Hacked"),
            ("amount", "1"),
            ("billing_cycle", "monthly"),
            ("next_billing_date", "2026-12-15"),
            ("status", "active"),
        ])
        .await
        .assert_forbidden();

    app.delete(format!("/subscriptions/{}", subscription.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.assert_database_has("subscriptions", json!({ "id": subscription.id }))
        .await;

    Ok(())
}
