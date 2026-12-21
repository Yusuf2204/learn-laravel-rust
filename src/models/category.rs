use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Expense, User};

#[model]
pub struct Category {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub slug: String,
    pub color: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,

    #[has_many]
    pub expenses: HasMany<Expense>,
}

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn update(user: &User, category: &Category) -> bool {
        user.id == category.user_id
    }

    pub fn delete(user: &User, category: &Category) -> bool {
        user.id == category.user_id
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            user: User::factory(),
            name: fake.word(),
            slug: fake.unique().slug(),
            color: Some(fake.pick(&["#3b82f6", "#10b981", "#f59e0b"]).to_string()),
        })
    }
}
