use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_access_protected_pages(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/categories").await.assert_redirect_to("/login");
    app.get("/expenses").await.assert_redirect_to("/login");
    app.get("/subscriptions").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_register(app: Application) {
    app.post("/register")
        .form([
            ("name", "Yusuf"),
            ("email", "yusuf@example.com"),
            ("password", "Password123!"),
            ("password_confirmation", "Password123!"),
        ])
        .await
        .assert_redirect_to("/dashboard");

    app.assert_database_has(
        "users",
        json!({
            "name": "Yusuf",
            "email": "yusuf@example.com",
        }),
    )
    .await;
}

#[laravel::test]
async fn users_can_login_and_logout(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard");

    app.post("/logout").acting_as(&user).await.assert_redirect_to("/");

    app.get("/dashboard").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn login_fails_with_wrong_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}
