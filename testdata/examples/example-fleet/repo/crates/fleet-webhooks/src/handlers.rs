//! The handlers of the webhooks of the partners.

use crate::state::State;
use crate::auth::Auth;
use fleet_billing::Unit as BillingUnit;
use fleet_orders::Unit as OrdersUnit;

/// One value of this module.
pub struct Handlers;

/// Opens the bindings of this crate.
pub fn open(env: &worker::Env) {
    let _ = env.kv("CACHE");
}
