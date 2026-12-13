//! The commands of the window that print and close an order.

use tauri::command;

/// Prints one order.
#[command]
pub fn print_order(number: String) -> String {
    format!("printed {number}")
}

/// Closes one order. The app does not register it, and it is still
/// listed.
#[command(rename_all = "snake_case")]
pub fn r#close_order(number: String) -> String {
    format!("closed {number}")
}
