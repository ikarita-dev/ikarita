//! Where the events between the parts are kept.

use crate::model::Model;

/// One value of this module.
pub struct Store;

/// Opens the bindings of this crate.
pub fn open(env: &worker::Env) {
    let _ = env.d1("AUDIT");
}
