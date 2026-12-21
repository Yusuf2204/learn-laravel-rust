use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard").acting_as(&user).await.assert_ok();

    Ok(())
}
