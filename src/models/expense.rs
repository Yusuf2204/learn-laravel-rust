use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Category;

#[model]
pub struct Expense {
    pub id: i64,
    pub category_id: i64,
    pub title: String,
    pub amount: i64,
    pub spent_at: Timestamp,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
}

#[factory(Expense)]
pub struct ExpenseFactory;

impl ExpenseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Expense> {
        create!(Expense {
            category: Category::factory(),
            title: fake.sentence(),
            amount: fake.number(10_000..=500_000),
            spent_at: laravel::now(),
            notes: None::<String>,
        })
    }
}
