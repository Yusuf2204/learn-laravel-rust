use app::models::{Category, Expense};
use laravel::testing::prelude::*;

#[laravel::test]
async fn category_and_expense_relationships_work(_app: Application) -> laravel::Result<()> {
    // 1. Buat 1 kategori & 2 pengeluaran lewat factory
    let category = Category::factory().create().await?;
    let expenses = Expense::factory()
        .count(2)
        .for_(Expense::category, &category)
        .create()
        .await?;

    // 2. Uji eager loading BelongsTo (Expense -> Category)
    let loaded_expenses = Expense::query()
        .with(Expense::category)
        .find_or_fail(expenses[0].id)
        .await?;

    assert_eq!(loaded_expenses.category.id, category.id);
    assert_eq!(loaded_expenses.category.name, category.name);

    // 3. Uji eager loading HasMany (Category -> Expenses)
    let loaded_category = Category::query()
        .with(Category::expenses)
        .find_or_fail(category.id)
        .await?;
    assert_eq!(loaded_category.expenses.len(), 2);

    Ok(())
}
