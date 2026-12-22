use laravel::queue::{Queueable, job};
use laravel::storage;

use crate::models::Expense;

#[derive(Queueable)]
pub struct ExportExpensesCsv {
    pub user_id: i64,
}

#[job]
impl ExportExpensesCsv {
    pub async fn handle(self) -> laravel::Result<()> {
        let expenses = Expense::query()
            .filter(Expense::user_id.eq(self.user_id))
            .with(Expense::category)
            .order_by(Expense::spent_at.desc())
            .order_by(Expense::id.desc())
            .get()
            .await?;

        let mut csv = String::from("title,category,amount,spent_at,notes\n");
        for expense in expenses {
            let notes = expense.notes.as_deref().unwrap_or("");
            csv.push_str(&format!(
                "\"{}\",\"{}\",{},{},\"{}\"\n",
                expense.title.replace('"', "\"\""),
                expense.category.name.replace('"', "\"\""),
                expense.amount,
                expense.spent_at,
                notes.replace('"', "\"\""),
            ));
        }

        storage::put(&format!("exports/expenses-{}.csv", self.user_id), csv).await?;

        Ok(())
    }
}
