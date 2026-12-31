use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    let pool = PgPoolOptions::new().connect("postgres://localhost/club").await.unwrap();
    let listener = tokio::net::TcpListener::bind(bike_club::config::tools::address()).await.unwrap();
    axum::serve(listener, bike_club::app(pool)).await.unwrap();
}
