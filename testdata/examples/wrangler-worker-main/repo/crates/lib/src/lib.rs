//! The code that only the Worker b uses.

use worker::{Env, Result};

/// Opens the database of the Worker that runs this code.
pub fn open(env: &Env) -> Result<()> {
    let _db = env.d1("DB")?;
    Ok(())
}
