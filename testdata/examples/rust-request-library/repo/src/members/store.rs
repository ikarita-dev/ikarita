//! Where the members are.

use sqlx::PgPool;

pub struct Member {
    pub id: i64,
    pub name: String,
}

#[async_trait::async_trait]
pub trait MemberStore: Send + Sync {
    async fn all(&self) -> sqlx::Result<Vec<Member>>;
    async fn find(&self, id: i64) -> sqlx::Result<Member>;
}

pub struct Postgres(pub PgPool);

#[async_trait::async_trait]
impl MemberStore for Postgres {
    async fn all(&self) -> sqlx::Result<Vec<Member>> {
        sqlx::query_as("SELECT id, name FROM members")
            .fetch_all(&self.0)
            .await
    }

    async fn find(&self, id: i64) -> sqlx::Result<Member> {
        const ONE: &str = "SELECT id, name FROM members WHERE id = $1";
        sqlx::query_as(ONE).bind(id).fetch_one(&self.0).await
    }
}
