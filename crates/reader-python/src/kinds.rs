use ikarita_model::{PartKind, Role, STATIC_FOLDER};

/// An App: a project, a list of packages, a Django project or a folder of
/// scripts (32a). The reader gives each App a more exact word.
pub const PYTHON_APP: PartKind = PartKind::new("python-app", Role::App, "Python program");
/// A folder between the App folder and a kept code file (32b).
pub const PYTHON_FOLDER: PartKind = PartKind::new("python-folder", Role::Inside, "folder");
/// A kept code file (32b).
pub const PYTHON_FILE: PartKind = PartKind::new("python-file", Role::Inside, "Python file");

/// Each kind of the reader; the static folder is a kind of the model.
pub(crate) const KINDS: &[PartKind] = &[PYTHON_APP, PYTHON_FOLDER, PYTHON_FILE, STATIC_FOLDER];
