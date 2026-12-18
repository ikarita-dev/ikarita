//! The forms that count.

use std::env;

/// Each form.
pub fn all(worker: &worker::Env) -> [Option<String>; 7] {
    let var = std::env::var("STRIPE_RUST_VAR").ok();
    let var_os = env::var_os("STRIPE_RUST_VAR_OS").map(|v| v.to_string_lossy().into_owned());
    let dotenvy = dotenvy::var("STRIPE_RUST_DOTENVY").ok();
    let macro_env = Some(env!("STRIPE_RUST_ENV_MACRO").to_owned());
    let option = option_env!("STRIPE_RUST_OPTION_ENV").map(str::to_owned);
    let secret = worker.secret("STRIPE_RUST_SECRET").ok().map(|s| s.to_string());
    let value = worker.var("STRIPE_RUST_WORKER_VAR").ok().map(|s| s.to_string());
    [var, var_os, dotenvy, macro_env, option, secret, value]
}
