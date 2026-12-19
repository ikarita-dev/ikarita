//! The kinds of the parts of the Ruby reader (27a, 27b; D204, D402): an
//! App, its folders and its code files.

use ikarita_model::{PartKind, Role};

/// An App: a gem, a Rails app, a Rack app or a Ruby program (27a). Its
/// reader gives each App a more exact word ("The word").
pub const RUBY_APP: PartKind = PartKind::new("ruby-app", Role::App, "Ruby program");
/// A folder between the App folder and a kept code file (27b).
pub const RUBY_FOLDER: PartKind = PartKind::new("ruby-folder", Role::Inside, "folder");
/// A kept code file (27b).
pub const RUBY_FILE: PartKind = PartKind::new("ruby-file", Role::Inside, "Ruby file");

/// Each kind of the reader.
pub(crate) const KINDS: &[PartKind] = &[RUBY_APP, RUBY_FOLDER, RUBY_FILE];
