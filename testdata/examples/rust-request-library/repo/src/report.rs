//! The report of the day. No request reaches it.

use crate::clock;
use crate::state::AppState;

pub async fn print(state: &AppState) {
    let total: i64 = sqlx::query_scalar("SELECT total FROM visits")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);
    println!("{}: {total}", clock::today());
}
