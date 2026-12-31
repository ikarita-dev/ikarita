use axum::routing::get;
use axum::Router;
use sqlx::PgPool;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

mod parcels;
mod totals;

pub fn routes(pool: PgPool) -> Router {
    let (more, _) = OpenApiRouter::new().routes(routes!(totals::by_day)).split_for_parts();
    Router::new().route("/parcels", get(parcels::list).post(parcels::add)).merge(more).with_state(pool)
}
