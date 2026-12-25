//! What the reader keeps and what it leaves out (27b, "What the reader
//! keeps", "What is left out"; D404, D406): the folders that Rails or the
//! gem loads, and the reason of each left-out file for the quiet line.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::LeftOutReason;

use crate::apps::Apps;
use crate::folders::STATIC;
use crate::paths::{at_or_below, file_name, folders_below, in_folder, is_rb};
use crate::word::{RAILS_APP, Words, is_gem, is_rack, is_rails};

/// The folders of tests, at any depth (27b).
const TESTS: [&str; 7] = [
    "test",
    "tests",
    "spec",
    "features",
    "fixtures",
    "factories",
    "testdata",
];
/// The folders of examples, at any depth.
const EXAMPLES: [&str; 4] = ["example", "examples", "sample", "samples"];
/// The folders of Homebrew, at any depth (D406).
const PACKAGING: [&str; 3] = ["formula", "homebrewformula", "casks"];
/// The built folders, directly in the App folder.
const BUILT: [&str; 5] = ["tmp", "log", "public", "coverage", "pkg"];
/// The folders of `app/` that a Rails app does not keep.
const NOT_APP: [&str; 3] = ["assets", "javascript", "views"];
/// The folders of `lib/` that a Rails app does not keep.
const NOT_LIB: [&str; 3] = ["tasks", "assets", "generators"];

/// What the reader does with one code file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Plan {
    Kept,
    Left(LeftOutReason),
    /// Not kept and not counted: a file outside the kept folders of a
    /// Rails app or a gem. It can come back by a `require` (27b).
    Outside,
}

/// The plan of one code file, with its App.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Code {
    pub app: usize,
    pub plan: Plan,
}

/// The plan of each code file of each App, and the code files of no App.
pub(crate) fn plan(
    repo: &[String],
    apps: &Apps,
    words: &[Words],
) -> (BTreeMap<String, Code>, BTreeSet<String>) {
    let executables: Vec<BTreeSet<String>> = (0..apps.list.len())
        .map(|at| executables(repo, apps, at, words[at].word))
        .collect();
    let mut plan = BTreeMap::new();
    let mut loose = BTreeSet::new();
    for path in repo {
        let owner = apps.owner(path);
        let executable = owner.is_some_and(|at| executables[at].contains(path));
        if !is_rb(path) && !executable {
            continue;
        }
        let Some(at) = owner else {
            if by_folder(&folders_below(".", path)).is_none() {
                loose.insert(path.clone());
            }
            continue;
        };
        let app = &apps.list[at];
        let ignore = app
            .application
            .as_ref()
            .map(|a| a.ignore.as_slice())
            .unwrap_or_default();
        let plan_of = if executable {
            Plan::Kept
        } else {
            let own = reason(&app.folder, path, words[at].word, ignore);
            let loads = |folder: &String| at_or_below(&in_folder(&app.folder, folder), path);
            let mut loaded = app.application.iter().flat_map(|own| &own.autoload);
            // A folder that the app loads is its code (33h).
            if own == Plan::Outside && is_rb(path) && loaded.any(loads) {
                Plan::Kept
            } else {
                own
            }
        };
        plan.insert(
            path.clone(),
            Code {
                app: at,
                plan: plan_of,
            },
        );
    }
    (plan, loose)
}

/// The executables of a gem: each file of `exe/`, and each name of
/// `executables` in the folder `bindir` (27b).
fn executables(repo: &[String], apps: &Apps, at: usize, word: &str) -> BTreeSet<String> {
    if !is_gem(word) {
        return BTreeSet::new();
    }
    let folder = &apps.list[at].folder;
    let exe = in_folder(folder, "exe");
    let mut all: BTreeSet<String> = repo
        .iter()
        .filter(|path| crate::paths::folder_of(path) == exe)
        .cloned()
        .collect();
    if let Some(spec) = apps.gemspec(at) {
        let bindir = in_folder(folder, spec.bindir.as_deref().unwrap_or("bin"));
        for name in &spec.executables {
            let path = in_folder(&bindir, name);
            if repo.binary_search(&path).is_ok() {
                all.insert(path);
            }
        }
    }
    all
}

/// The reason of a folder or a name at any depth: third-party,
/// packaging, tests, examples.
pub(crate) fn by_folder(folders: &[&str]) -> Option<LeftOutReason> {
    let lower: Vec<String> = folders.iter().map(|f| f.to_ascii_lowercase()).collect();
    let any = |list: &[&str]| lower.iter().any(|f| list.contains(&f.as_str()));
    if folders.iter().any(|f| {
        f.starts_with('.') || matches!(*f, "vendor" | "node_modules" | "testdata" | "target")
    }) {
        Some(LeftOutReason::ThirdParty)
    } else if any(&PACKAGING) {
        Some(LeftOutReason::Packaging)
    } else if any(&TESTS) {
        Some(LeftOutReason::Tests)
    } else if any(&EXAMPLES) {
        Some(LeftOutReason::Examples)
    } else {
        None
    }
}

/// True for the name of a test file: `<x>_test.rb`, `<x>_spec.rb`,
/// and `test_<x>.rb` outside `app/` of a Rails app, where
/// `test_notifications_controller.rb` answers a request.
fn is_test_name(name: &str, in_app: bool) -> bool {
    let starts = !in_app && name.starts_with("test_");
    name.ends_with("_test.rb") || name.ends_with("_spec.rb") || starts
}

/// The plan of one code file of an App by its path (27b).
pub(crate) fn reason(folder: &str, path: &str, word: &str, ignore: &[String]) -> Plan {
    let folders = folders_below(folder, path);
    let first = folders.first().copied().unwrap_or_default();
    let second = folders.get(1).copied().unwrap_or_default();
    let rails = is_rails(word);
    if let Some(reason) = by_folder(&folders) {
        return Plan::Left(reason);
    }
    if is_test_name(file_name(path), rails && first == "app") {
        return Plan::Left(LeftOutReason::Tests);
    }
    let in_lib_tool = first == "lib" && matches!(second, "generators" | "rails");
    if in_lib_tool
        && folders[2..]
            .iter()
            .any(|f| matches!(*f, "templates" | "template"))
    {
        return Plan::Left(LeftOutReason::Generated);
    }
    let db = folders
        .windows(2)
        .any(|pair| pair[0] == "db" && matches!(pair[1], "migrate" | "seeds"));
    let scripts = matches!(first, "bin" | "script" | "scripts")
        || (rails && first == "db")
        || (first == "lib" && second == "generators");
    if db || scripts {
        return Plan::Left(LeftOutReason::Scripts);
    }
    if (rails || is_rack(word)) && first == "config" {
        return Plan::Left(LeftOutReason::Configuration);
    }
    // `public` of a Rails app is its static folder (28a, D504).
    if BUILT.contains(&first) && !(word == RAILS_APP && first == STATIC) {
        return Plan::Left(LeftOutReason::Built);
    }
    if rails {
        let app = first == "app" && folders.len() > 1 && !NOT_APP.contains(&second);
        let lib = first == "lib"
            && !NOT_LIB.contains(&second)
            && !ignore.iter().any(|name| name == second);
        return if app || lib {
            Plan::Kept
        } else {
            Plan::Outside
        };
    }
    if is_gem(word) {
        return if first == "lib" {
            Plan::Kept
        } else {
            Plan::Outside
        };
    }
    Plan::Kept
}

#[cfg(test)]
mod tests;
