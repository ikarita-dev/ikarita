//! Two ways to tell a member something.

use sqlx::PgPool;

use crate::members::Member;

#[async_trait::async_trait]
pub trait Notifier {
    async fn send(&self, member: &Member) -> sqlx::Result<()>;
}

pub struct OnPaper {
    db: PgPool,
}

pub struct InLog;

#[async_trait::async_trait]
impl Notifier for OnPaper {
    async fn send(&self, member: &Member) -> sqlx::Result<()> {
        sqlx::query("INSERT INTO notices (member_id, body) VALUES ($1, 'late')")
            .bind(member.id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl Notifier for InLog {
    async fn send(&self, member: &Member) -> sqlx::Result<()> {
        tracing::info!("update members set reminded: {}", member.name);
        Ok(())
    }
}
