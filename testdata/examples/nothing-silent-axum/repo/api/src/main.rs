mod sheds;
mod stats;
mod visits;

use axum::routing::{get, post};
use axum::Router;
use sqlx::PgPool;

#[tokio::main]
async fn main() {
    let pool = PgPool::connect(&std::env::var("DATABASE_URL").unwrap()).await.unwrap();
    sheds::prepare(&pool).await;
    let app = Router::new()
        .route("/visits", get(visits::list))
        .route("/visits/new", post(visits::add))
        .route("/stats", get(stats::show))
        .route("/sheds", get(sheds::list))
        .with_state(pool);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
