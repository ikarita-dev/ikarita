//! The web app of a bicycle club.

use axum::Router;
use sqlx::PgPool;

pub mod admin;
pub mod auth;
pub mod bikes;
pub mod config;
pub mod errors;
pub mod events;
pub mod invoices;
pub mod mail;
pub mod members;
pub mod money;
pub mod pages;
pub mod payments;
pub mod photos;
pub mod reports;
pub mod rides;
pub mod time;
pub mod trips;

pub fn app(pool: PgPool) -> Router {
    Router::new()
        .merge(auth::http::routes(false))
        .merge(admin::http::routes())
        .merge(bikes::http::routes())
        .merge(events::http::routes())
        .merge(invoices::http::routes())
        .merge(members::http::routes())
        .merge(payments::http::routes())
        .merge(photos::http::routes())
        .merge(reports::http::routes())
        .merge(rides::http::routes())
        .merge(trips::http::routes())
        .with_state(pool)
}
