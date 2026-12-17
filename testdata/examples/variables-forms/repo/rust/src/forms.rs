//! The forms that count.

use std::env;

/// Each form.
pub fn all(worker: &Env) -> Vec<Option<String>> {
    vec![
        std::env::var("STRIPE_RUST_VAR").ok(),
        env::var_os("STRIPE_RUST_VAR_OS").map(|v| v.to_string_lossy().into_owned()),
        dotenvy::var("STRIPE_RUST_DOTENVY").ok(),
        Some(env!("STRIPE_RUST_ENV_MACRO").to_owned()),
        option_env!("STRIPE_RUST_OPTION_ENV").map(str::to_owned),
        worker.secret("STRIPE_RUST_SECRET"),
        worker.var("STRIPE_RUST_WORKER_VAR"),
    ]
}

/// The environment of a Worker.
pub struct Env;

impl Env {
    /// A secret.
    pub fn secret(&self, _name: &str) -> Option<String> {
        None
    }

    /// A variable.
    pub fn var(&self, _name: &str) -> Option<String> {
        None
    }
}
