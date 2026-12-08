use laravel::prelude::*;

use crate::http::handlers::{categories, dashboard, expenses, subscriptions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/dashboard", dashboard::show);

    // Categories
    route.get("/categories", categories::index);
    route.post("/categories", categories::store);
    route.delete("/categories/{category}", categories::destroy);

    // Expenses
    route.get("/expenses", expenses::index);
    route.post("/expenses", expenses::store);
    route.patch("/expenses/{expense}", expenses::update);
    route.delete("/expenses/{expense}", expenses::destroy);

    // Subscription
    route.get("/subscriptions", subscriptions::index);
    route.post("/subscriptions", subscriptions::store);
    route.patch("/subscriptions/{subscription}", subscriptions::update);
    route.delete("/subscriptions/{subscription}", subscriptions::destroy);

    route.fallback(async || laravel::abort(404));
}
