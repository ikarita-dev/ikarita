//! Bills the customers for each trip.

pub mod model;
pub mod service;
pub mod rules;
pub mod store;
pub mod error;
pub mod convert;

/// One value of `fleet-billing`.
pub struct Unit;
