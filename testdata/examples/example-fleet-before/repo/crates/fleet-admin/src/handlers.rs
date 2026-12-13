use crate::state::State;
use crate::auth::Auth;
use fleet_drivers::Unit as DriversUnit;
use fleet_vehicles::Unit as VehiclesUnit;

/// One value of this module.
pub struct Handlers;

/// The trips of the day, as the rows of the list.
#[tauri::command]
pub fn list_trips() -> Vec<String> {
    Vec::new()
}

/// Moves a trip to another driver.
#[tauri::command]
pub fn move_trip(trip: String, driver: String) -> String {
    format!("{trip} to {driver}")
}
