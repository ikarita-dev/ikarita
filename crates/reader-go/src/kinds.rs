//! The kinds of the parts of the Go reader (02a, D204): the role and the
//! word of each. They have the form `cut`, so that a repository with Rust
//! and Go shows the two apart (D215).

use ikarita_model::{PartKind, Role};

/// A Go module: an app.
pub const GO_MODULE: PartKind = PartKind::new("go-module", Role::App, "Go module").cut();
/// A Go package of a Go module.
pub const GO_PACKAGE: PartKind = PartKind::new("go-package", Role::Inside, "Go package").cut();

/// Each kind of the reader.
pub(crate) const KINDS: &[PartKind] = &[GO_MODULE, GO_PACKAGE];
