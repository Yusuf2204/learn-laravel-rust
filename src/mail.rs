use laravel::mail::Mailable;
use laravel::time::civil::Date;

#[derive(Mailable)]
#[mail(subject = "Pengingat Tagihan: {subscription_name}")]
pub struct RenewalReminder {
    pub user_name: String,
    pub subscription_name: String,
    pub amount: i64,
    pub next_billing_date: Date,
}
