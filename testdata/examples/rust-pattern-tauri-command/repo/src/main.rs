//! The desktop app that shows the orders of the day.

mod commands;

/// The orders of the day, as the rows of the list.
#[tauri::command]
async fn load_orders() -> Result<Vec<String>, String> {
    Ok(Vec::new())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![load_orders, commands::print_order])
        .run(tauri::generate_context!())
        .expect("the desktop app runs");
}
