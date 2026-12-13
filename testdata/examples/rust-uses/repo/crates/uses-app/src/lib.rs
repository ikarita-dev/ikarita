//! The app of the example.

mod api;
mod jobs;
pub mod model;

use jobs::Job;

pub fn first() -> Job {
    jobs::start()
}
