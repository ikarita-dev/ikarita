//! Reads and writes the products.

use worker::Env;

/// The statement that reads the names of the products.
const NAMES: &str = "SELECT name FROM products ORDER BY name";

/// The names of all products, in the order of the names.
///
/// A product with no name is not in the list.
pub async fn names(env: &Env) -> worker::Result<Vec<String>> {
    let database = env.d1("DB")?;
    let rows = database.prepare(NAMES).all().await?;
    let names: Vec<serde_json::Value> = rows.results()?;
    Ok(names
        .into_iter()
        .filter_map(|row| row.get("name").and_then(|name| name.as_str()).map(str::to_owned))
        .collect())
}
