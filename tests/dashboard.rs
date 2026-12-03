use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_page_renders(app: Application) {
    app.get("/dashboard").await.assert_ok();
}
