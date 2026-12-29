//! The manifests that a reader reads with no answer of the command of their
//! language (05a).

use crate::values::Program;

/// A manifest whose parts come from the files alone: the command is
/// missing, or too old for the manifest (05a). The command `map` says it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FromFiles {
    pub manifest: String,
    pub command: Program,
    /// True when the command is not on the `PATH`.
    pub missing: bool,
    /// The version of the language that the manifest asks for.
    pub version: Option<String>,
}
