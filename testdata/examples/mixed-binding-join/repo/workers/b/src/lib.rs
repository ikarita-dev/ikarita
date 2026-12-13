//! The Worker B.

use worker::Env;

/// Reads the database.
pub async fn read(env: &Env) -> worker::Result<()> {
    let _database = env.d1("DB")?;
    Ok(())
}
