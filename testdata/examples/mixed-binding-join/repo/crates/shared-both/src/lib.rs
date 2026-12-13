//! The code that both Workers use.

use worker::Env;

/// Reads the database.
pub async fn read(env: &Env) -> worker::Result<()> {
    let _database = env.d1("DB")?;
    Ok(())
}
