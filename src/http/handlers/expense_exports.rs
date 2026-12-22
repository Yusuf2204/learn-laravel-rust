use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::expenses;
use crate::jobs::ExportExpensesCsv;
use crate::models::User;

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    ExportExpensesCsv { user_id: user.id }.dispatch().await?;

    Ok(redirect!(expenses::index))
}
