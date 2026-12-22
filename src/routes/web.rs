use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

// auth
use crate::http::handlers::{dashboard, registrations, sessions};
// core handlers
use crate::http::handlers::{categories, expenses, subscriptions};
// export
use crate::http::handlers::expense_exports;

pub fn routes(route: &mut Router) {
    // auth and dashboard
    route.redirect("/", "/dashboard");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);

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

        // Export
        route.post("/expenses/exports", expense_exports::store);
    });

    route.fallback(async || laravel::abort(404));
}
