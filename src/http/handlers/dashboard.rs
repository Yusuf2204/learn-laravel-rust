use laravel::inertia::{self, Page, props};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
// otomatis ubah snake_case -> camelCase saat jadi JSON
struct DashboardSummary {
    monthly_expenses: i64,
    active_subscriptions: i64,
    upcoming_bills: i64,
}

#[laravel::auth::page(home)]
pub async fn show() -> Page {
    let summary = DashboardSummary {
        monthly_expenses: 1_250_000,
        active_subscriptions: 7,
        upcoming_bills: 1,
    };

    inertia::render(
        "Dashboard",
        props! {
            laravelVersion => laravel::VERSION,
            summary,
        },
    )
}
