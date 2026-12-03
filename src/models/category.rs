use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Expense;

#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub color: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub expenses: HasMany<Expense>,
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            name: fake.word(),
            slug: fake.unique().slug(),
            color: Some(fake.pick(&["#3b82f6", "#10b981", "#f59e0b"]).to_string()),
        })
    }
}
