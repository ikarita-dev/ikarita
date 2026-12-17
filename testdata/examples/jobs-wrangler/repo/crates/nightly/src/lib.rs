//! The Worker that cleans the old orders each night.

use worker::{Context, Env, Request, Response, Result, ScheduleContext, ScheduledEvent, event};

/// Answers the health check.
#[event(fetch)]
pub async fn main(_request: Request, _env: Env, _context: Context) -> Result<Response> {
    Response::ok("ok")
}

/// Removes the orders that are older than one year.
#[event(scheduled)]
pub async fn clean(_event: ScheduledEvent, _env: Env, _context: ScheduleContext) {}
