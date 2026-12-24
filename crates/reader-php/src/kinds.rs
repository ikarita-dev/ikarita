use ikarita_model::{CONFIG_FOLDER, PartKind, ROUTE_FILE, Role, STATIC_FOLDER, TEMPLATE_FOLDER};

/// An App: a Laravel, Symfony or CakePHP app, a Composer package, a PHP
/// website or a PHP program (31a). The reader gives each App a more exact
/// word.
pub const PHP_APP: PartKind = PartKind::new("php-app", Role::App, "PHP program");
/// A folder between the App folder and a kept code file (31b).
pub const PHP_FOLDER: PartKind = PartKind::new("php-folder", Role::Inside, "folder");
/// A kept code file (31b).
pub const PHP_FILE: PartKind = PartKind::new("php-file", Role::Inside, "PHP file");

/// A schedule of `Schedule` of Laravel (31f).
pub const LARAVEL_SCHEDULE: PartKind =
    PartKind::new("laravel-schedule", Role::Job, "Laravel schedule");
/// A schedule of the Scheduler of Symfony (31f).
pub const SYMFONY_SCHEDULE: PartKind =
    PartKind::new("symfony-schedule", Role::Job, "Symfony schedule");

/// Each kind of the reader; the static folder and the parts of a request
/// (33b) are kinds of the model.
pub(crate) const KINDS: &[PartKind] = &[
    PHP_APP,
    PHP_FOLDER,
    PHP_FILE,
    LARAVEL_SCHEDULE,
    SYMFONY_SCHEDULE,
    STATIC_FOLDER,
    ROUTE_FILE,
    TEMPLATE_FOLDER,
    CONFIG_FOLDER,
];
