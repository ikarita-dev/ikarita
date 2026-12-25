//! The pages for the people who run the library.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};

use crate::error::Reply;
use crate::session::Librarian;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    guarded(
        Router::new()
            .nest("/late", late_loans())
            .route("/visits", get(visits))
            .route("/export/{table}", get(export)),
    )
}

/// Each address of the router needs a person.
fn guarded(router: Router<AppState>) -> Router<AppState> {
    router.layer(axum::middleware::from_extractor::<Librarian>())
}

fn late_loans() -> Router<AppState> {
    Router::new().route("/", get(late))
}

async fn late(State(state): State<AppState>) -> Reply<Json<Vec<String>>> {
    let loans = ledger::late(&state.db).await?;
    Ok(Json(loans.into_iter().map(|loan| loan.member).collect()))
}

async fn visits(State(state): State<AppState>) -> Reply<Json<i64>> {
    let row = sqlx::query_file!("queries/count_visits.sql")
        .fetch_one(&state.db)
        .await?;
    sqlx::query("SELECT 1 FROM pg_stat_activity")
        .execute(&state.db)
        .await?;
    Ok(Json(row.total))
}

async fn export(State(state): State<AppState>, Path(table): Path<String>) -> Reply<()> {
    let sql = format!("SELECT * FROM {table}");
    sqlx::query(&sql).execute(&state.db).await?;
    Ok(())
}
