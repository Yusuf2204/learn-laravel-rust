use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Category, Expense};

#[laravel::input(fills = Expense)]
#[validate(anyone)]
pub struct StoreExpense {
    #[validate(exists(Category::id))]
    pub category_id: i64,
    #[validate(required, max_length(150))]
    pub title: String,
    #[validate(min_value(1))]
    pub amount: i64,
    pub spent_at: Timestamp,
    #[validate(max_length(500))]
    pub notes: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let expenses = Expense::query()
        .with(Expense::category)
        .order_by(Expense::spent_at.desc())
        .order_by(Expense::id.desc())
        .get()
        .await?;

    let categories = Category::query().order_by(Category::name.asc()).get().await?;

    let start_of_month = laravel::now()
        .with()
        .day(1)
        .hour(0)
        .minute(0)
        .second(0)
        .subsec_nanosecond(0)
        .build()?
        .timestamp();

    let monthly_total = Expense::query()
        .filter(Expense::spent_at.ge(start_of_month))
        .sum::<i64>(Expense::amount)
        .await?
        .unwrap_or(0);

    Ok(inertia::render(
        "Expenses/Index",
        props! {
            expenses,
            categories,
            monthlyTotal => monthly_total,
        },
    ))
}

pub async fn store(Valid(form): Valid<StoreExpense>) -> laravel::Result<Redirect> {
    create!(Expense { ..form }).await?;

    Ok(redirect!(index))
}

pub async fn update(mut expense: Expense, Valid(form): Valid<StoreExpense>) -> laravel::Result<Redirect> {
    update!(expense { ..form }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(expense: Expense) -> laravel::Result<Redirect> {
    expense.delete().await?;

    Ok(redirect!(index))
}
