//! The browser code of an App of another reader (27a, "One box for a
//! Rails app"; D423). Two Apps only build the code that a different App
//! runs, and the core puts their parts inside it:
//!
//! - a `package.json` whose scripts only build and test, for example
//!   `esbuild app/javascript/*.*` or `bin/rails tailwindcss:build`, with no
//!   `main`, `module`, `browser`, `exports` or `bin`, no framework, no
//!   `index.html`, no Wrangler file and no other package that names it;
//! - the folder `app/javascript` of a folder with `config/importmap.rb`
//!   (importmap of Rails), or `assets` of a folder with `importmap.php`
//!   (AssetMapper of Symfony), with no package.
//!
//! In or below the folder of a Rails, PHP or Python app, the tools of a backend
//! (`vite`, `mix`, `encore`) build too, and a `vite.config.js` is no sign
//! of a website: these two rules need the host, so that no other
//! repository changes (31a, D556). In the folder of a PHP app itself, a
//! package joins unless a script starts a program.
//!
//! A `package.json` with a script that starts its own program, for example
//! `node server.js`, stays its own App.

use crate::apps::{App, FRAMEWORKS, Source, has_config};
use crate::host::Host;
use crate::manifest::Package;
use crate::paths::{file_name, in_folder};
use crate::scan::Repo;

/// The word of the folder of the browser code.
pub(crate) const BROWSER_CODE: &str = "browser code";

/// The files that hold an import map, with the folder of its browser code
/// from the folder of the app.
const MAPS: [(&str, &str); 2] = [
    ("config/importmap.rb", "app/javascript"),
    ("importmap.php", "assets"),
];

/// The folder of the browser code of an import map, from the path of the
/// map.
pub(crate) fn importmap_folder(path: &str) -> Option<String> {
    MAPS.iter().find_map(|(map, code)| {
        let app = path.strip_suffix(map)?;
        (app.is_empty() || app.ends_with('/')).then(|| format!("{app}{code}"))
    })
}

/// The import map of the folder of its browser code.
pub(crate) fn importmap_file(repo: &Repo<'_>, folder: &str) -> Option<String> {
    MAPS.iter().find_map(|(map, code)| {
        let app = folder.strip_suffix(code)?;
        Some(format!("{app}{map}")).filter(|path| repo.has(path))
    })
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

/// The build tools of a package inside the folder of a backend.
const BACKEND_BUILD: [&str; 5] = ["vite", "vp", "mix", "encore", "webpack-cli"];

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

fn command(text: &str, host: bool) -> Command {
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
    if BUILD.contains(&first) || (host && BACKEND_BUILD.contains(&first)) {
        Command::Build
    } else if TEST.contains(&first) || (first == "node" && rest.contains(&"--test")) {
        Command::Other
    } else {
        Command::Program
    }
}

/// The commands of the scripts.
fn commands(scripts: &[String]) -> impl Iterator<Item = &str> {
    scripts
        .iter()
        .flat_map(|script| script.split(['&', ';', '|']))
        .filter(|text| !text.trim().is_empty())
}

/// True when the scripts only build and test, and one builds.
fn only_builds(scripts: &[String], host: bool) -> bool {
    let commands: Vec<Command> = commands(scripts).map(|text| command(text, host)).collect();
    commands.contains(&Command::Build) && !commands.contains(&Command::Program)
}

/// True when a script starts a code file of the package that is no build
/// script: `node server.js`, not `node build/esbuild.mjs`.
fn starts_program(repo: &Repo<'_>, folder: &str, scripts: &[String]) -> bool {
    commands(scripts)
        .filter(|text| command(text, true) == Command::Program)
        .flat_map(|text| crate::apps::script_files(text, folder))
        .filter(|path| repo.has(path))
        .any(|path| {
            let inside = path.strip_prefix(folder).unwrap_or(&path);
            let stem = file_name(&path).split('.').next().unwrap_or_default();
            !BUILD.contains(&stem)
                && !inside
                    .split('/')
                    .any(|name| matches!(name, "build" | "script" | "scripts" | "bin"))
        })
}

/// True when the package only builds the browser code of another App.
fn builds_only(repo: &Repo<'_>, folder: &str, package: &Package) -> bool {
    let named = package.name.as_deref().is_some_and(|name| {
        repo.packages
            .iter()
            .any(|(other, p)| *other != folder && p.runtime().any(|dep| dep.name == name))
    });
    let own = package.has_entry
        || package.has_bin
        || named
        || repo.has(&in_folder(folder, "index.html"))
        || repo.workers.iter().any(|worker| worker.folder() == folder);
    let framework = |host: bool| {
        FRAMEWORKS
            .iter()
            .filter(|f| !(host && **f == "vite"))
            .any(|f| has_config(repo, folder, f))
    };
    if own {
        return false;
    }
    if !framework(false) && only_builds(&package.scripts, false) {
        return true;
    }
    if framework(true) || !Host::above(repo, folder) {
        return false;
    }
    only_builds(&package.scripts, true)
        || (Host::of(repo, folder) == Some(Host::Php)
            && !starts_program(repo, folder, &package.scripts))
}

/// True for a package in the folder of a Python project whose scripts build
/// the browser code of that project (32a).
pub(crate) fn builds_for_python(repo: &Repo<'_>, folder: &str, package: &Package) -> bool {
    Host::of(repo, folder) == Some(Host::Python)
        && only_builds(&package.scripts, true)
        && repo.has_folder(&Host::Python.browser_folder(repo, folder))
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

/// True when the folder of a website is in the folder of a package that
/// only builds the browser code of a Rails or PHP app (D423), and not in a
/// folder of that app: the website is an App of its own (D433).
pub(crate) fn beside_host(repo: &Repo<'_>, app: &App, folder: &str) -> bool {
    let rest = if app.folder == "." {
        folder
    } else {
        folder
            .strip_prefix(app.folder.as_str())
            .and_then(|rest| rest.strip_prefix('/'))
            .unwrap_or("")
    };
    let first = rest.split('/').next().unwrap_or("");
    !first.is_empty()
        && first != "."
        && !Host::of(repo, &app.folder)
            .unwrap_or(Host::Rails)
            .folders()
            .contains(&first)
        && joins(repo, app)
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

/// The folder of the browser code of a joining App.
pub(crate) fn browser_folder(repo: &Repo<'_>, app: &App) -> String {
    if app.source == Source::Importmap {
        app.folder.clone()
    } else {
        Host::of(repo, &app.folder)
            .unwrap_or(Host::Rails)
            .browser_folder(repo, &app.folder)
    }
}

#[cfg(test)]
mod tests;
