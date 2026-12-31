use sqlx::postgres::PgPoolOptions;

mod desk;
mod error;
mod post;

#[tokio::main]
async fn main() {
    let pool = PgPoolOptions::new().connect("postgres://localhost/parcels").await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, desk::routes(pool)).await.unwrap();
}
