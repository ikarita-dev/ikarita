//! The share service: one Cloudflare Worker that stores and serves locked snapshots.
//!
//! It stores only locked bytes and cannot read them (D83): it has the
//! layout of the share crate without its feature `lock`. The rules are
//! written against `platform::Platform`, so that the unit tests run them
//! natively with a stand-in of the bucket, the rate limits and the assets;
//! `cloudflare.rs` binds them to the Workers runtime (14b, 14e, 14f).

#![forbid(unsafe_code)]

mod answer;
mod api;
mod cloudflare;
mod cors;
mod pages;
mod platform;
mod route;
mod sender;
mod share;
mod site;
mod sweep;
mod time;

use worker::{Context, Env, Request, Response, ScheduleContext, ScheduledEvent, event};

use crate::cloudflare::{Cloudflare, Received, response};

/// Each request goes through the Worker (`run_worker_first`), so that each
/// header is set in one place (14b).
#[event(fetch)]
async fn fetch(request: Request, env: Env, _context: Context) -> worker::Result<Response> {
    let platform = Cloudflare::new(env);
    let settings = platform.settings();
    let mut received = Received::new(request);
    let head = received.method_is_head();
    let answer = route::answer(&platform, &mut received, &settings).await;
    response(answer, head)
}

/// The cron trigger: guard 2 of the expiry (14b).
#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _context: ScheduleContext) {
    let platform = Cloudflare::new(env);
    let now = platform.settings().now;
    sweep::sweep(&platform, now).await;
}

#[cfg(test)]
mod api_tests;
#[cfg(test)]
mod cors_tests;
#[cfg(test)]
mod fake;
#[cfg(test)]
mod pages_tests;
#[cfg(test)]
mod site_tests;
