//! Reads the items from the database.

use worker::{Env, Result};

/// Counts the items.
pub fn count(env: &Env) -> Result<()> {
    let _db = env.d1("DB")?;
    Ok(())
}
