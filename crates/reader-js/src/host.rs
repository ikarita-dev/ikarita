use crate::paths::{in_folder, upward};
use crate::scan::Repo;

/// The kind of an App of another reader whose box takes the JavaScript of
/// its folder (27a, D423; 31a, D556; 32a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Host {
    Rails,
    /// A Laravel, Symfony or CakePHP app, or a PHP website.
    Php,
    /// A Python project or a list of its packages (32a).
    Python,
}

/// The files beside a `composer.json` that show an app of a framework
/// (31a, "The Apps").
const PHP_APP: [&str; 9] = [
    "artisan",
    "bootstrap/app.php",
    "bin/console",
    "config/bundles.php",
    "src/Kernel.php",
    "app/AppKernel.php",
    "src/Application.php",
    "bin/cake.php",
    "webroot/index.php",
];
/// The first page of a PHP website.
const PHP_PAGE: [&str; 6] = [
    "index.php",
    "public/index.php",
    "web/index.php",
    "webroot/index.php",
    "htdocs/index.php",
    "www/index.php",
];

/// The files that show a Python project in a folder (32a, "The Apps").
const PYTHON_APP: [&str; 5] = [
    "manage.py",
    "pyproject.toml",
    "setup.py",
    "requirements.txt",
    "Pipfile",
];

/// The folders where the browser code of a Python app is, in the order of
/// the search.
const PYTHON_BROWSER: [&str; 5] = ["assets", "static_src", "static/src", "static/js", "client"];

/// The folders that a PHP app serves.
const WEB: [&str; 5] = ["public", "web", "webroot", "htdocs", "www"];

/// The folders where the browser code of a PHP app is, in the order of
/// the search.
const PHP_BROWSER: [&str; 5] = [
    "resources/js",
    "resources/ts",
    "resources/assets/js",
    "assets",
    "webroot/js",
];

/// The folders of a host that hold no website of their own (D433).
const RAILS_FOLDERS: [&str; 12] = [
    "app", "bin", "config", "db", "lib", "log", "public", "spec", "storage", "test", "tmp",
    "vendor",
];
const PHP_FOLDERS: [&str; 22] = [
    "app",
    "assets",
    "bin",
    "bootstrap",
    "config",
    "database",
    "htdocs",
    "lang",
    "lib",
    "logs",
    "plugins",
    "public",
    "resources",
    "routes",
    "src",
    "storage",
    "templates",
    "tests",
    "var",
    "vendor",
    "web",
    "webroot",
];
const PYTHON_FOLDERS: [&str; 6] = ["app", "assets", "src", "static", "static_src", "templates"];

impl Host {
    /// The host whose App folder is the folder.
    pub(crate) fn of(repo: &Repo<'_>, folder: &str) -> Option<Host> {
        let has = |names: &[&str]| names.iter().any(|name| repo.has(&in_folder(folder, name)));
        if has(&["config/application.rb"]) {
            Some(Host::Rails)
        } else if has(&PHP_PAGE) || (has(&["composer.json"]) && has(&PHP_APP)) {
            Some(Host::Php)
        } else if has(&PYTHON_APP) {
            Some(Host::Python)
        } else {
            None
        }
    }

    /// True when a host is at or above the folder.
    pub(crate) fn above(repo: &Repo<'_>, folder: &str) -> bool {
        upward(folder).any(|folder| Host::of(repo, folder).is_some())
    }

    /// True for a folder below the folder that a PHP app serves: a page in
    /// it, for example of a copied library, is a file of that app and no
    /// website of its own (31a, D605).
    pub(crate) fn serves(repo: &Repo<'_>, folder: &str) -> bool {
        upward(folder).skip(1).any(|above| {
            let first = folder
                .strip_prefix(above)
                .map_or(folder, |rest| rest.trim_start_matches('/'))
                .split('/')
                .next();
            first.is_some_and(|name| WEB.contains(&name))
                && Host::of(repo, above) == Some(Host::Php)
        })
    }

    pub(crate) fn folders(self) -> &'static [&'static str] {
        match self {
            Host::Rails => &RAILS_FOLDERS,
            Host::Php => &PHP_FOLDERS,
            Host::Python => &PYTHON_FOLDERS,
        }
    }

    /// The folder of the browser code, from the folder of the host.
    pub(crate) fn browser_folder(self, repo: &Repo<'_>, folder: &str) -> String {
        let folders = match self {
            Host::Rails => &[][..],
            Host::Php => &PHP_BROWSER,
            Host::Python => &PYTHON_BROWSER,
        };
        let found = folders
            .iter()
            .map(|name| in_folder(folder, name))
            .find(|path| repo.has_folder(path));
        found.unwrap_or_else(|| in_folder(folder, "app/javascript"))
    }
}

#[cfg(test)]
mod tests;
