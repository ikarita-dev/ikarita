//! The books on the shelf.

use sqlx::PgPool;

pub struct Book {
    pub id: i64,
    pub title: String,
}

pub struct Loan {
    pub id: i64,
}

const FINES: &str = "SELECT 1 FROM fines";

const COLUMNS: &str = "id, title";

pub struct Shelf {
    db: PgPool,
}

macro_rules! insert_book {
    ($db:expr, $title:expr) => {
        sqlx::query("INSERT INTO books (title) VALUES ($1)")
            .bind($title)
            .execute($db)
    };
}

impl Shelf {
    pub async fn all(&self) -> sqlx::Result<Vec<Book>> {
        let sql = format!("SELECT {COLUMNS} FROM books ORDER BY title");
        sqlx::query_as(&sql).fetch_all(&self.db).await
    }

    pub async fn with_loans(&self, id: i64) -> sqlx::Result<(Book, Vec<Loan>)> {
        let book = sqlx::query_as("SELECT id, title FROM books WHERE id = $1")
            .bind(id)
            .fetch_one(&self.db)
            .await?;
        let loans = sqlx::query_as("SELECT id FROM loans WHERE book_id = $1")
            .bind(id)
            .fetch_all(&self.db)
            .await?;
        Ok((book, loans))
    }

    pub async fn add(&self, title: &str) -> sqlx::Result<()> {
        insert_book!(&self.db, title).await?;
        tracing::info!("insert into visits is not what {title} does");
        Ok(())
    }
}

impl Loan {
    pub async fn is_late(&self, db: &PgPool) -> bool {
        sqlx::query(&format!("{FINES} WHERE loan_id = $1"))
            .bind(self.id)
            .fetch_optional(db)
            .await
            .is_ok()
    }
}
