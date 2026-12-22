use app::jobs::ExportExpensesCsv;
use app::models::{Expense, User};
use laravel::testing::prelude::*;
use laravel::{queue, storage};

#[laravel::test]
async fn exporting_expenses_dispatches_a_job(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;

    app.post("/expenses/exports")
        .acting_as(&user)
        .await
        .assert_redirect_to("/expenses");

    queue.assert_pushed_times::<ExportExpensesCsv>(1);
    queue.assert_pushed_where::<ExportExpensesCsv>(|job| job.user_id == user.id);

    Ok(())
}

#[laravel::test]
async fn export_expenses_csv_job_writes_csv_file(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let expense = Expense::factory().recycle(&user).create().await?;

    ExportExpensesCsv { user_id: user.id }.handle().await?;

    let path = format!("exports/expenses-{}.csv", user.id);
    disk.assert_exists(&path).await;

    let bytes = storage::get(&path).await?;
    let content = String::from_utf8_lossy(&bytes);
    assert!(content.contains(&expense.title));

    Ok(())
}
