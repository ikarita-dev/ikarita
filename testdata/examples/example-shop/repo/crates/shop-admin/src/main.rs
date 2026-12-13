//! The window of the desktop app, with the commands that it calls.

/// The orders, as the rows of the list.
#[tauri::command]
fn list_orders() -> Vec<String> {
    Vec::new()
}

/// Changes the price of a product, in cents.
#[tauri::command]
fn set_price(product: String, cents: i64) -> Result<(), String> {
    if cents < 0 {
        return Err(format!("the price of {product} cannot be below zero"));
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![list_orders, set_price])
        .run(tauri::generate_context!())
        .expect("the desktop app runs");
}
