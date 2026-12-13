//! What the walk of a module tree gives: the occurrences of the modules
//! and the scopes of code (04b, "The module tree").

use std::rc::Rc;

use ikarita_model::{Place, Span, Text};

use crate::code::ScopeCode;

/// One `mod` item that is a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Occurrence {
    /// The number of the module path, from the root of the target.
    pub module: usize,
    pub code: Place,
    /// The lines of a module written inside a file.
    pub span: Option<Span>,
    /// The file of a module in its own file.
    pub file: Option<String>,
    /// The file that holds the `mod` item.
    pub holder: String,
    /// The module folder of the file; `None` for a module written inside a
    /// file, or a file that a `#[path]` attribute gave.
    pub folder: Option<String>,
    pub description: Option<Text>,
}

/// One scope of code that the walk visits, with its module path in the
/// target: the code of a file, or of the body of an inline module.
pub(crate) struct Scope {
    /// The number of the module path.
    pub module: usize,
    /// The file that holds the code.
    pub file: String,
    pub(super) code: Rc<ScopeCode>,
}

impl Scope {
    /// The code of the scope.
    pub(crate) fn code(&self) -> &ScopeCode {
        &self.code
    }
}
