//! The handlers of the dispatch of the drivers.

use crate::state::State;
use crate::auth::Auth;
use fleet_routing::Unit as RoutingUnit;
use fleet_tracking::Unit as TrackingUnit;

/// One value of this module.
pub struct Handlers;

/// Opens the bindings of this crate.
pub fn open(env: &worker::Env) {
    let _ = env.kv("CACHE");
}
