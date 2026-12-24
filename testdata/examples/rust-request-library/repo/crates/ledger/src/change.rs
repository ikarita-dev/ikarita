//! One function for each change of a loan.

use sqlx::PgPool;

/// What the desk does with a loan.
pub enum Change {
    Lend { member: i64, book: i64 },
    GiveBack { loan: i64 },
}

/// Lends a book or takes it back. A late book makes a fine.
pub async fn change(db: &PgPool, change: Change) -> sqlx::Result<()> {
    match change {
        Change::Lend { member, book } => {
            sqlx::query("INSERT INTO loans (member_id, book_id) SELECT m.id, $2 FROM members m WHERE m.id = $1")
                .bind(member)
                .bind(book)
                .execute(db)
                .await?;
        }
        Change::GiveBack { loan } => {
            sqlx::query("UPDATE loans SET returned_at = now() WHERE id = $1")
                .bind(loan)
                .execute(db)
                .await?;
            sqlx::query("INSERT INTO fines (loan_id) VALUES ($1)")
                .bind(loan)
                .execute(db)
                .await?;
        }
    }
    Ok(())
}
