use ikarita_model::{PartKind, Role, STATIC_FOLDER};

/// An App: a Laravel, Symfony or CakePHP app, a Composer package, a PHP
/// website or a PHP program (31a). The reader gives each App a more exact
/// word.
pub const PHP_APP: PartKind = PartKind::new("php-app", Role::App, "PHP program");
/// A folder between the App folder and a kept code file (31b).
pub const PHP_FOLDER: PartKind = PartKind::new("php-folder", Role::Inside, "folder");
/// A kept code file (31b).
pub const PHP_FILE: PartKind = PartKind::new("php-file", Role::Inside, "PHP file");

/// Each kind of the reader; the static folder is a kind of the model.
pub(crate) const KINDS: &[PartKind] = &[PHP_APP, PHP_FOLDER, PHP_FILE, STATIC_FOLDER];
