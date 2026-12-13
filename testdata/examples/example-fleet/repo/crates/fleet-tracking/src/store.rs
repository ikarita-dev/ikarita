//! Where the positions of the vehicles are kept.

use crate::model::Model;

/// One value of this module.
pub struct Store;

/// Opens the bindings of this crate.
pub fn open(env: &worker::Env) {
    let _ = env.kv("CACHE");
}
