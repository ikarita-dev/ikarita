//! The handlers of the API.

use super::super::jobs;
use super::total;
use crate::api;

pub fn run() {
    jobs::start();
}
