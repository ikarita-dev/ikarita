//! Keeps the answers for a short time.

use worker::{kv::KvStore, Env, Result};

/// The store of the cache.
pub fn store(env: &Env) -> Result<KvStore> {
    env.kv(super::config::CACHE)
}
