//! The code that only Worker A uses.

use worker::Env;

/// Reads the database.
pub async fn read(env: &Env) -> worker::Result<()> {
    let _database = env.d1("DB")?;
    Ok(())
}
