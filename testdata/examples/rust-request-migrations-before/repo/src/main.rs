//! Starts the seed library.

mod loans;
mod seeds;

use axum::Router;
use axum::routing::{get, post};

fn main() {
    let app: Router<sqlx::PgPool> = Router::new()
        .route("/seeds", get(seeds::list))
        .route("/loans", post(loans::take).delete(loans::bring_back));
    drop(app);
}
