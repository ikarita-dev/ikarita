//! The kinds of the parts of the Rust reader (02a, D204): the role and the
//! word of each.

use ikarita_model::{PartKind, Role};

/// A crate: an app, also a library crate (D204).
pub(crate) const CRATE: PartKind = PartKind::new("crate", Role::App, "crate");
/// A module of a crate.
pub(crate) const MODULE: PartKind = PartKind::new("module", Role::Inside, "module");

/// The root file of a `bin` target of a crate with a library (D366).
pub(crate) const BINARY: PartKind = PartKind::new("binary", Role::Inside, "binary");

/// Each kind of the reader.
pub(crate) const KINDS: &[PartKind] = &[CRATE, MODULE, BINARY];
