//! What each handler gets.

use std::sync::Arc;

use sqlx::PgPool;

use crate::members::MemberStore;
use crate::notify::Notifier;
use crate::shelf::Shelf;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub shelf: Arc<Shelf>,
    pub members: Arc<dyn MemberStore>,
    pub notifier: Arc<dyn Notifier + Send + Sync>,
    pub lends: bool,
}

impl AppState {
    pub async fn open() -> Self {
        todo!()
    }
}
