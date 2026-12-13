//! Reads and writes the orders.

use shop_core::Order;
use worker::Env;

/// The statement that writes an order.
const INSERT: &str = "INSERT INTO orders (number, email) VALUES (?1, ?2)";

/// Writes a new order.
///
/// The order must have a number that no other order has.
pub async fn write(env: &Env, order: &Order) -> worker::Result<()> {
    let statement = INSERT.trim();
    let database = env.d1("DB")?;
    database
        .prepare(statement)
        .bind(&[order.number().into(), order.email().into()])?
        .run()
        .await?;
    Ok(())
}
