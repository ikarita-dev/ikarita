use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{LeftOutReason, ReaderError};

use crate::apps::{App, Apps, Source};
use crate::child::PhpFiles;
use crate::paths::{at_or_below, below, file_name, folder_of, folders_below, in_folder, is_php};

/// The folders of tests outside the code that Composer loads (31b).
const TESTS: [&str; 6] = [
    "test",
    "tests",
    "spec",
    "fixtures",
    "datafixtures",
    "testdata",
];
/// The same inside that code: there, `Test` and `Spec` are also words of an
/// app, for example a test of a laboratory (D599).
const TESTS_INSIDE: [&str; 4] = ["tests", "fixtures", "datafixtures", "testdata"];
const EXAMPLES: [&str; 4] = ["example", "examples", "sample", "samples"];
/// The folders with the configuration of an app, directly in its folder.
const CONFIGURATION: [&str; 5] = ["config", "routes", "bootstrap", "lang", "translations"];
/// The folders that the app or a tool writes, directly in its folder.
const BUILT: [&str; 5] = ["var", "tmp", "log", "logs", "storage"];
/// The names of the files that configure a tool, directly in the folder.
const TOOLS: [&str; 6] = [
    "rector.php",
    "ecs.php",
    "deploy.php",
    "monorepo-builder.php",
    "castor.php",
    "composer-dependency-analyser.php",
];

/// What the reader does with one code file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Plan {
    Kept,
    Left(LeftOutReason),
    /// Not kept and not counted: a file that Composer does not load. It can
    /// come back by a `require`.
    Outside,
}

/// The plan of one code file, with its App.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Code {
    pub app: usize,
    pub plan: Plan,
}

/// The plan of each code file of each App, and the code files of no App.
/// A template is in neither: it is no code file (31b).
///
/// # Errors
///
/// `ReadFailed` when a file of `bin` cannot be read.
pub(crate) fn plan(
    repo: &[String],
    apps: &Apps,
    files: &PhpFiles,
) -> Result<(BTreeMap<String, Code>, BTreeSet<String>), ReaderError> {
    let programs = programs(repo, apps, files)?;
    let core: BTreeSet<&str> = repo
        .iter()
        .filter_map(|path| path.strip_suffix("wp-includes/version.php"))
        .map(|folder| folder.strip_suffix('/').unwrap_or("."))
        .collect();
    let mut plan = BTreeMap::new();
    let mut loose = BTreeSet::new();
    for path in repo {
        if !is_php(path) && !programs.contains(path) {
            continue;
        }
        let is_core = is_wordpress(path)
            || (file_name(path).starts_with("wp-") && core.contains(folder_of(path)));
        let Some(at) = apps.owner(path) else {
            if !is_core && by_folder(&folders_below(".", path)).is_none() {
                loose.insert(path.clone());
            }
            continue;
        };
        if is_view(&apps.list[at], path) {
            continue;
        }
        let of_path = if is_core {
            Plan::Left(LeftOutReason::ThirdParty)
        } else if programs.contains(path) {
            Plan::Kept
        } else {
            reason(apps, at, path)
        };
        plan.insert(
            path.clone(),
            Code {
                app: at,
                plan: of_path,
            },
        );
    }
    Ok((plan, loose))
}

/// The files of `bin` of each `composer.json` that are PHP code: the first
/// line of the others names another program.
fn programs(
    repo: &[String],
    apps: &Apps,
    files: &PhpFiles,
) -> Result<BTreeSet<String>, ReaderError> {
    let mut found = BTreeSet::new();
    for at in 0..apps.list.len() {
        for path in apps.composer(at).map_or(&[][..], |composer| &composer.bin) {
            if repo.binary_search(path).is_err() || apps.owner(path) != Some(at) {
                continue;
            }
            let start = files.bytes(path, 128)?;
            let first = start.split(|byte| *byte == b'\n').next().unwrap_or(&[]);
            if first.windows(3).any(|word| word == b"php") {
                found.insert(path.clone());
            }
        }
    }
    Ok(found)
}

fn is_wordpress(path: &str) -> bool {
    folders_below(".", path)
        .iter()
        .any(|name| matches!(*name, "wp-admin" | "wp-includes"))
}

/// True for a template of the view folders of a framework (31b).
pub(crate) fn is_view(app: &App, path: &str) -> bool {
    let folders = folders_below(&app.folder, path);
    let pair = |first: &str, second: &str| {
        folders
            .windows(2)
            .any(|pair| pair[0] == first && pair[1] == second)
    };
    match app.source {
        Source::Laravel => pair("resources", "views"),
        Source::Symfony => folders.first() == Some(&"templates"),
        Source::Cake => {
            folders.first() == Some(&"templates")
                || pair("src", "Template")
                || (folders.first() == Some(&"plugins") && folders.contains(&"templates"))
        }
        Source::Package => folders.first() == Some(&"templates") || pair("resources", "views"),
        Source::Plain => false,
    }
}

/// The reason of a folder at any depth outside the code of an App:
/// third-party, tests, examples.
pub(crate) fn by_folder(folders: &[&str]) -> Option<LeftOutReason> {
    let lower: Vec<String> = folders.iter().map(|f| f.to_ascii_lowercase()).collect();
    let any = |list: &[&str]| lower.iter().any(|f| list.contains(&f.as_str()));
    if folders.iter().any(|f| {
        f.starts_with('.') || matches!(*f, "vendor" | "node_modules" | "testdata" | "target")
    }) {
        Some(LeftOutReason::ThirdParty)
    } else if any(&TESTS) {
        Some(LeftOutReason::Tests)
    } else if any(&EXAMPLES) {
        Some(LeftOutReason::Examples)
    } else {
        None
    }
}

/// The plan of one code file of an App by its path (31b).
pub(crate) fn reason(apps: &Apps, at: usize, path: &str) -> Plan {
    let app = &apps.list[at];
    let folders = folders_below(&app.folder, path);
    let first = folders.first().copied().unwrap_or_default();
    let name = file_name(path);
    let root = apps
        .composer(at)
        .filter(|_| app.source != Source::Plain)
        .and_then(|composer| composer.autoload.root_of(path));
    let by_name = match &root {
        // Above the loaded folder each name counts; inside it, few.
        Some(root) => {
            let above = if root.len() < path.len() {
                below(&app.folder, root).split('/').collect()
            } else {
                folders.clone()
            };
            let inside = folders_below(root, path)
                .iter()
                .any(|name| TESTS_INSIDE.contains(&name.to_ascii_lowercase().as_str()));
            by_folder(&above).or(inside.then_some(LeftOutReason::Tests))
        }
        None => by_folder(&folders),
    };
    if let Some(reason) = by_name {
        return Plan::Left(reason);
    }
    if folders.contains(&"stubs") || name.starts_with("_ide_helper") || name == ".phpstorm.meta.php"
    {
        return Plan::Left(LeftOutReason::Generated);
    }
    let pair = |one: &str, list: &[&str]| {
        folders
            .windows(2)
            .any(|pair| pair[0] == one && list.contains(&pair[1]))
    };
    let script = pair("database", &["migrations", "seeders", "seeds", "factories"])
        || pair("src", &["Migrations"])
        || pair("config", &["Migrations", "Seeds"])
        || matches!(first, "migrations" | "bin" | "scripts");
    if script {
        return Plan::Left(LeftOutReason::Scripts);
    }
    if root.is_some() {
        return Plan::Kept;
    }
    let tool = folders.is_empty()
        && (TOOLS.contains(&name) || name.starts_with(".php") || name.starts_with(".php-cs-fixer"));
    let front = app.source.is_framework()
        && name == "index.php"
        && (folders.is_empty() || app.web.as_deref() == Some(folder_of(path)));
    let config = app.manifest.is_some() && CONFIGURATION.contains(&first);
    if tool || front || config {
        return Plan::Left(LeftOutReason::Configuration);
    }
    if BUILT.contains(&first) && app.manifest.is_some() {
        return Plan::Left(LeftOutReason::Built);
    }
    if app.source == Source::Plain {
        Plan::Kept
    } else {
        Plan::Outside
    }
}

/// The files and folders that a tool writes into the served folder of a
/// framework (31b, "The static folder").
const WRITTEN: [&str; 7] = [
    "build",
    "bundles",
    "storage",
    "vendor",
    "assets/manifest.json",
    "hot",
    "mix-manifest.json",
];

/// True for a built file of the served folder of an App.
pub(crate) fn is_built(app: &App, path: &str) -> bool {
    let Some(web) = app.web.as_deref().filter(|_| app.source.is_framework()) else {
        return false;
    };
    WRITTEN
        .iter()
        .any(|name| at_or_below(&in_folder(web, name), path))
}

#[cfg(test)]
mod tests;
