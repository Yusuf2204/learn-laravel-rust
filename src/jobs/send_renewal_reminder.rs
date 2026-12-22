use laravel::mail;
use laravel::queue::{Queueable, job};

use crate::mail::RenewalReminder;
use crate::models::Subscription;

#[derive(Queueable)]
pub struct SendRenewalReminder {
    pub subscription_id: i64,
}

#[job]
impl SendRenewalReminder {
    pub async fn handle(self) -> laravel::Result<()> {
        let subscription = Subscription::query()
            .with(Subscription::user)
            .find_or_fail(self.subscription_id)
            .await?;

        let reminder = RenewalReminder {
            user_name: subscription.user.name.clone(),
            subscription_name: subscription.name.clone(),
            amount: subscription.amount,
            next_billing_date: subscription.next_billing_date,
        };

        mail::to(subscription.user.email.as_str()).send(reminder).await?;

        Ok(())
    }
}
