use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Category;

#[laravel::input(fills = Category)]
#[validate(anyone)]
pub struct StoreCategory {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, max_length(100), unique(Category::slug))]
    pub slug: String,
    #[validate(max_length(20))]
    pub color: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let categories = Category::query().order_by(Category::name.asc()).get().await?;

    Ok(inertia::render("Categories/Index", props! {categories}))
}

pub async fn store(Valid(form): Valid<StoreCategory>) -> laravel::Result<Redirect> {
    create!(Category { ..form }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(category: Category) -> laravel::Result<Redirect> {
    category.delete().await?;

    Ok(redirect!(index))
}
