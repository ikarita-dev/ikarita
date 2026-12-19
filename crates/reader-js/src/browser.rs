//! The browser code of an App of another reader (27a, "One box for a
//! Rails app"; D423). Two Apps only build the code that a different App
//! runs, and the core puts their parts inside it:
//!
//! - a `package.json` whose scripts only build and test, for example
//!   `esbuild app/javascript/*.*` or `bin/rails tailwindcss:build`, with no
//!   `main`, `module`, `browser`, `exports` or `bin`, no framework, no
//!   `index.html`, no Wrangler file and no other package that names it;
//! - the folder `app/javascript` of a folder with `config/importmap.rb`
//!   (importmap of Rails), with no package.
//!
//! A `package.json` with a script that starts its own program, for example
//! `node server.js`, stays its own App.

use crate::apps::{App, FRAMEWORKS, Source, has_config};
use crate::manifest::Package;
use crate::paths::in_folder;
use crate::scan::Repo;

/// The word of the folder of the browser code.
pub(crate) const BROWSER_CODE: &str = "browser code";

/// The folder of the browser code of importmap, from the folder of
/// `config/importmap.rb`.
pub(crate) fn importmap_folder(rails: &str) -> String {
    in_folder(rails, "app/javascript")
}

/// The tools of a script that builds the browser code.
const BUILD: [&str; 12] = [
    "esbuild",
    "tailwindcss",
    "@tailwindcss/cli",
    "sass",
    "postcss",
    "rollup",
    "webpack",
    "bin/rails",
    "./bin/rails",
    "rails",
    "cssbundling",
    "jsbundling",
];

/// The tools of a script that runs the tests.
const TEST: [&str; 5] = ["vitest", "jest", "mocha", "playwright", "eslint"];

/// What one command of a script does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Build,
    /// A test, or a call of another script of the package.
    Other,
    Program,
}

fn command(text: &str) -> Command {
    let mut words = text
        .split_whitespace()
        .skip_while(|word| word.contains('=') && !word.starts_with('-'));
    let Some(mut first) = words.next() else {
        return Command::Other;
    };
    if matches!(first, "npx" | "bunx") {
        first = words.next().unwrap_or("");
    } else if matches!(first, "npm" | "pnpm" | "yarn" | "bun") {
        match words.next() {
            Some("exec" | "dlx" | "x") => first = words.next().unwrap_or(""),
            // `pnpm run build` and `yarn build` call another script.
            _ => return Command::Other,
        }
    }
    let rest: Vec<&str> = words.collect();
    if BUILD.contains(&first) {
        Command::Build
    } else if TEST.contains(&first) || (first == "node" && rest.contains(&"--test")) {
        Command::Other
    } else {
        Command::Program
    }
}

/// True when the scripts only build and test, and one builds.
fn only_builds(scripts: &[String]) -> bool {
    let commands: Vec<Command> = scripts
        .iter()
        .flat_map(|script| script.split(['&', ';', '|']))
        .filter(|text| !text.trim().is_empty())
        .map(command)
        .collect();
    commands.contains(&Command::Build) && !commands.contains(&Command::Program)
}

/// True when the package only builds the browser code of another App.
fn builds_only(repo: &Repo<'_>, folder: &str, package: &Package) -> bool {
    let named = package.name.as_deref().is_some_and(|name| {
        repo.packages
            .iter()
            .any(|(other, p)| *other != folder && p.runtime().any(|dep| dep.name == name))
    });
    !package.has_entry
        && !package.has_bin
        && !named
        && !repo.has(&in_folder(folder, "index.html"))
        && !FRAMEWORKS.iter().any(|f| has_config(repo, folder, f))
        && !repo.workers.iter().any(|worker| worker.folder() == folder)
        && only_builds(&package.scripts)
}

/// True when the App only builds the code of an App of another reader.
pub(crate) fn joins(repo: &Repo<'_>, app: &App) -> bool {
    match app.source {
        Source::Importmap => true,
        Source::Package => repo
            .packages
            .get(app.folder.as_str())
            .is_some_and(|package| builds_only(repo, &app.folder, package)),
        _ => false,
    }
}

/// The folders of a Rails app that hold no website of its own (D433).
const RAILS_FOLDERS: [&str; 12] = [
    "app", "bin", "config", "db", "lib", "log", "public", "spec", "storage", "test", "tmp",
    "vendor",
];

/// True when the folder of a website is in the folder of a package that
/// only builds the browser code of a Rails app (D423), and not in a folder
/// of Rails: the website is an App of its own (D433).
pub(crate) fn beside_rails(repo: &Repo<'_>, app: &App, folder: &str) -> bool {
    let rest = if app.folder == "." {
        folder
    } else {
        folder
            .strip_prefix(app.folder.as_str())
            .and_then(|rest| rest.strip_prefix('/'))
            .unwrap_or("")
    };
    let first = rest.split('/').next().unwrap_or("");
    !first.is_empty() && first != "." && !RAILS_FOLDERS.contains(&first) && joins(repo, app)
}

/// True for a default error page of a Rails app (D437): `public/404.html`
/// or `public/406-unsupported-browser.html` in a folder with
/// `config/application.rb`. Rails makes them; they are no pages of the
/// app.
pub(crate) fn rails_error_page(repo: &Repo<'_>, folder: &str, page: &str) -> bool {
    let rest = if folder == "." {
        Some(page)
    } else {
        page.strip_prefix(folder)
            .and_then(|rest| rest.strip_prefix('/'))
    };
    let Some(name) = rest
        .and_then(|rest| rest.strip_prefix("public/"))
        .and_then(|rest| rest.strip_suffix(".html"))
    else {
        return false;
    };
    let (code, words) = name.split_at(name.len().min(3));
    code.len() == 3
        && code.bytes().all(|byte| byte.is_ascii_digit())
        && (words.is_empty()
            || words.strip_prefix('-').is_some_and(|words| {
                !words.is_empty()
                    && words
                        .bytes()
                        .all(|byte| byte.is_ascii_lowercase() || byte == b'-')
            }))
        && repo.has(&in_folder(folder, "config/application.rb"))
}

/// The folder of the browser code of a joining App: `app/javascript`.
pub(crate) fn browser_folder(app: &App) -> String {
    if app.source == Source::Importmap {
        app.folder.clone()
    } else {
        in_folder(&app.folder, "app/javascript")
    }
}

#[cfg(test)]
mod tests;
