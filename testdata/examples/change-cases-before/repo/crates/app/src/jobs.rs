//! The jobs that the app runs each night.

use data::Cache;

/// Runs each job one time.
pub fn run(cache: &Cache) -> usize {
    cache.size()
}
