use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Category;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BillingCycle {
    Monthly,
    Yearly,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionStatus {
    Active,
    Paused,
    Cancelled,
}

#[model]
pub struct Subscription {
    pub id: i64,
    pub category_id: i64,
    pub name: String,
    pub amount: i64,
    pub billing_cycle: BillingCycle,
    pub next_billing_date: laravel::time::civil::Date,
    pub status: SubscriptionStatus,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
}

impl Subscription {
    pub fn monthly_cost(&self) -> i64 {
        match self.billing_cycle {
            BillingCycle::Monthly => self.amount,
            BillingCycle::Yearly => self.amount / 12,
        }
    }
}

#[factory(Subscription)]
pub struct SubscriptionFactory;

impl SubscriptionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Subscription> {
        create!(Subscription {
            category: Category::factory(),
            name: fake.company(),
            amount: fake.number(50_000..=500_000),
            billing_cycle: BillingCycle::Monthly,
            next_billing_date: laravel::time::today(),
            status: SubscriptionStatus::Active,
            notes: None::<String>,
        })
    }
}
