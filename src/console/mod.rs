mod inspire;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::jobs::SendRenewalReminder;
use crate::models::{Subscription, SubscriptionStatus};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(dispatch_renewal_reminders).daily();
}

pub async fn dispatch_renewal_reminders() -> laravel::Result<()> {
    let today = laravel::time::today();
    let cutoff = today.plus(3.days());

    let upcoming = Subscription::query()
        .filter(Subscription::status.eq(SubscriptionStatus::Active))
        .filter(Subscription::next_billing_date.ge(today))
        .filter(Subscription::next_billing_date.le(cutoff))
        .get()
        .await?;

    for subscription in upcoming {
        SendRenewalReminder {
            subscription_id: subscription.id,
        }
        .dispatch()
        .await?;
    }

    Ok(())
}
