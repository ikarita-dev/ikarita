use worker::Env;

/// The statements that make the tables, in order.
const TABLES: [&str; 2] = ["CREATE TABLE IF NOT EXISTS orders (number TEXT PRIMARY KEY, email TEXT)", "CREATE TABLE IF NOT EXISTS products (name TEXT PRIMARY KEY, cents INTEGER)"];

/// Makes the tables of the database when they are not there.
pub async fn migrate(env: &Env) -> worker::Result<()> {
    let database = env.d1("DB")?;
    for table in TABLES {
        database.prepare(table).run().await?;
    }
    Ok(())
}
