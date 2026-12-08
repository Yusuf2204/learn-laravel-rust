use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{BillingCycle, Category, Subscription, SubscriptionStatus};

#[laravel::query]
#[derive(Serialize)]
pub struct SubscriptionFilters {
    pub status: Option<SubscriptionStatus>,
    pub category_id: Option<i64>,
}

#[laravel::input(fills = Subscription)]
#[validate(anyone)]
pub struct StoreSubscription {
    #[validate(exists(Category::id))]
    pub category_id: i64,
    #[validate(required, max_length(150))]
    pub name: String,
    #[validate(min_value(1))]
    pub amount: i64,
    pub billing_cycle: BillingCycle,
    pub next_billing_date: Date,
    pub status: SubscriptionStatus,
    #[validate(max_length(500))]
    pub notes: Option<String>,
}

pub async fn index(Query(filters): Query<SubscriptionFilters>) -> laravel::Result<Page> {
    let mut query = Subscription::query().with(Subscription::category);

    if let Some(status) = filters.status {
        query = query.filter(Subscription::status.eq(status));
    }
    if let Some(category_id) = filters.category_id {
        query = query.filter(Subscription::category_id.eq(category_id));
    }

    let subscriptions = query
        .order_by(Subscription::next_billing_date.asc())
        .order_by(Subscription::id.asc())
        .paginate(10)
        .await?;

    let categories = Category::query().order_by(Category::name.asc()).get().await?;

    let active_subscriptions = Subscription::query()
        .filter(Subscription::status.eq(SubscriptionStatus::Active))
        .get()
        .await?;

    let monthly_estimate: i64 = active_subscriptions.iter().map(Subscription::monthly_cost).sum();
    let yearly_estimate: i64 = monthly_estimate * 12;

    Ok(inertia::render(
        "Subscriptions/Index",
        props! {
            subscriptions,
            categories,
            filters,
            monthlyEstimate => monthly_estimate,
            yearlyEstimate => yearly_estimate,
        },
    ))
}

pub async fn store(Valid(form): Valid<StoreSubscription>) -> laravel::Result<Redirect> {
    create!(Subscription { ..form }).await?;

    Ok(redirect!(index))
}

pub async fn update(
    mut subscription: Subscription,
    Valid(form): Valid<StoreSubscription>,
) -> laravel::Result<Redirect> {
    update!(subscription { ..form }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(subscription: Subscription) -> laravel::Result<Redirect> {
    subscription.delete().await?;

    Ok(redirect!(index))
}
