use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Expense, Subscription, SubscriptionStatus, User};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DashboardSummary {
    monthly_expenses: i64,
    active_subscriptions: usize,
    monthly_subscription_estimate: i64,
    upcoming_bills: usize,
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let start_of_month = laravel::now()
        .with()
        .day(1)
        .hour(0)
        .minute(0)
        .second(0)
        .subsec_nanosecond(0)
        .build()?
        .timestamp();

    let monthly_expenses = Expense::query()
        .filter(Expense::user_id.eq(user.id))
        .filter(Expense::spent_at.ge(start_of_month))
        .sum::<i64>(Expense::amount)
        .await?
        .unwrap_or(0);

    let active_subscriptions = Subscription::query()
        .filter(Subscription::user_id.eq(user.id))
        .filter(Subscription::status.eq(SubscriptionStatus::Active))
        .get()
        .await?;

    let monthly_subscription_estimate: i64 = active_subscriptions.iter().map(Subscription::monthly_cost).sum();

    let today = laravel::time::today();
    let upcoming_cutoff = today.plus(7.days());

    let upcoming_subscriptions = Subscription::query()
        .filter(Subscription::user_id.eq(user.id))
        .filter(Subscription::status.eq(SubscriptionStatus::Active))
        .filter(Subscription::next_billing_date.ge(today))
        .filter(Subscription::next_billing_date.le(upcoming_cutoff))
        .with(Subscription::category)
        .order_by(Subscription::next_billing_date.asc())
        .order_by(Subscription::id.asc())
        .limit(5)
        .get()
        .await?;

    let recent_expenses = Expense::query()
        .filter(Expense::user_id.eq(user.id))
        .with(Expense::category)
        .order_by(Expense::spent_at.desc())
        .order_by(Expense::id.desc())
        .limit(5)
        .get()
        .await?;

    let summary = DashboardSummary {
        monthly_expenses,
        active_subscriptions: active_subscriptions.len(),
        monthly_subscription_estimate,
        upcoming_bills: upcoming_subscriptions.len(),
    };

    Ok(inertia::render(
        "Dashboard",
        props! {
            laravelVersion => laravel::VERSION,
            summary,
            recentExpenses => recent_expenses,
            upcomingSubscriptions => upcoming_subscriptions,
        },
    ))
}
