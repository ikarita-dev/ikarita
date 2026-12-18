//! Reads and writes the files.

use worker::{Bucket, Env, Result};

use crate::config::FILES;

/// The bucket of the files.
pub fn bucket(env: &Env) -> Result<Bucket> {
    env.bucket(FILES)
}
