use app::console::dispatch_renewal_reminders;
use app::jobs::SendRenewalReminder;
use app::mail::RenewalReminder;
use app::models::{Subscription, SubscriptionStatus};
use laravel::testing::prelude::*;
use laravel::{mail, queue};

#[laravel::test]
async fn scheduler_dispatches_reminders_only_for_active_upcoming_subscriptions(
    _app: Application,
) -> laravel::Result<()> {
    let queue = queue::fake();
    let today = laravel::time::today();

    // 1. Active & jatuh tempo 2 hari lagi -> HARUS di-dispatch
    let due_soon = Subscription::factory()
        .state(move |s, _| {
            s.status(SubscriptionStatus::Active)
                .next_billing_date(today.plus(2.days()))
        })
        .create()
        .await?;

    // 2. Active tapi jatuh tempo 10 hari lagi -> TIDAK di-dispatch
    Subscription::factory()
        .state(move |s, _| {
            s.status(SubscriptionStatus::Active)
                .next_billing_date(today.plus(10.days()))
        })
        .create()
        .await?;

    // 3. Jatuh tempo besok tapi status Paused -> TIDAK di-dispatch
    Subscription::factory()
        .state(move |s, _| {
            s.status(SubscriptionStatus::Paused)
                .next_billing_date(today.plus(1.day()))
        })
        .create()
        .await?;

    dispatch_renewal_reminders().await?;

    queue.assert_pushed_times::<SendRenewalReminder>(1);
    queue.assert_pushed_where::<SendRenewalReminder>(|job| job.subscription_id == due_soon.id);

    Ok(())
}

#[laravel::test]
async fn send_renewal_reminder_job_sends_email(_app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let subscription = Subscription::factory().create().await?;

    SendRenewalReminder {
        subscription_id: subscription.id,
    }
    .handle()
    .await?;

    mail.assert_sent_times::<RenewalReminder>(1);
    mail.assert_sent_where::<RenewalReminder>(|sent| sent.mailable().subscription_name == subscription.name);

    Ok(())
}
