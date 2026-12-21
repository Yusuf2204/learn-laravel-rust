use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Category, Expense, ExpensePolicy, User};

#[laravel::input(fills = Expense)]
#[validate(authenticated)]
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

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let expenses = Expense::query()
        .filter(Expense::user_id.eq(user.id))
        .with(Expense::category)
        .order_by(Expense::spent_at.desc())
        .order_by(Expense::id.desc())
        .get()
        .await?;

    let categories = Category::query()
        .filter(Category::user_id.eq(user.id))
        .order_by(Category::name.asc())
        .get()
        .await?;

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
        .filter(Expense::user_id.eq(user.id))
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

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreExpense>,
) -> laravel::Result<Redirect> {
    create!(Expense {
        user_id: user.id,
        ..form
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut expense: Expense,
    Valid(form): Valid<StoreExpense>,
) -> laravel::Result<Redirect> {
    user.authorize(ExpensePolicy::update, &expense).await?;
    update!(expense { ..form }).await?;

    Ok(redirect!(index))
}
pub async fn destroy(Authenticated(user): Authenticated<User>, expense: Expense) -> laravel::Result<Redirect> {
    user.authorize(ExpensePolicy::delete, &expense).await?;
    expense.delete().await?;

    Ok(redirect!(index))
}
