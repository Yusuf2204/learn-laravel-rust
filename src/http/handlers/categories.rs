use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Category, CategoryPolicy, User};

#[laravel::input(fills = Category)]
#[validate(authenticated)]
pub struct StoreCategory {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, max_length(100), unique(Category::slug))]
    pub slug: String,
    #[validate(max_length(20))]
    pub color: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let categories = Category::query()
        .filter(Category::user_id.eq(user.id))
        .order_by(Category::name.asc())
        .get()
        .await?;

    Ok(inertia::render("Categories/Index", props! { categories }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreCategory>,
) -> laravel::Result<Redirect> {
    create!(Category {
        user_id: user.id,
        ..form
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::delete, &category).await?;
    category.delete().await?;

    Ok(redirect!(index))
}
