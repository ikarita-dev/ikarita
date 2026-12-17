//! The kinds of the parts of the Rust reader (02a, D204): the role and the
//! word of each.

use ikarita_model::{PartKind, Role};

/// A crate: an app, also a library crate (D204).
pub(crate) const CRATE: PartKind = PartKind::new("crate", Role::App, "crate");
/// A module of a crate.
pub(crate) const MODULE: PartKind = PartKind::new("module", Role::Inside, "module");

/// Each kind of the reader.
pub(crate) const KINDS: &[PartKind] = &[CRATE, MODULE];
