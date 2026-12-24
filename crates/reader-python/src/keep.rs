use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::LeftOutReason;

use crate::apps::{Apps, Source};
use crate::paths::{
    Repo, at_or_below, file_name, folder_of, folders_below, in_folder, is_code, is_notebook,
    is_python,
};

const THIRD_PARTY: [&str; 7] = [
    "site-packages",
    "node_modules",
    "_vendor",
    "vendor",
    "vendored",
    "__pycache__",
    "target",
];
const TESTS: [&str; 6] = [
    "test",
    "tests",
    "unit_test",
    "unit_tests",
    "testdata",
    "fixtures",
];
const EXAMPLES: [&str; 4] = ["example", "examples", "sample", "samples"];
const DOCUMENTS: [&str; 3] = ["doc", "docs", "documentation"];
/// The folders of scripts, directly in the App folder.
const SCRIPTS: [&str; 5] = ["scripts", "script", "bin", "tools", "ci"];
const BENCHMARKS: [&str; 2] = ["benchmark", "benchmarks"];
/// The files that configure a tool, directly in the App folder.
const TOOLS: [&str; 8] = [
    "noxfile.py",
    "toxfile.py",
    "fabfile.py",
    "dodo.py",
    "pavement.py",
    "conanfile.py",
    "hatch_build.py",
    "gunicorn.conf.py",
];

/// What the reader does with one code file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Plan {
    Kept,
    Left(LeftOutReason),
    /// Not kept and not counted: a file outside the module of a project
    /// that builds Rust code.
    Outside,
}

/// The plan of one code file, with its App.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Code {
    pub app: usize,
    pub plan: Plan,
}

/// The plan of each code file of each App, and the code files of no App.
pub(crate) fn plan(repo: &Repo<'_>, apps: &Apps) -> (BTreeMap<String, Code>, BTreeSet<String>) {
    let mut plan = BTreeMap::new();
    let mut loose = BTreeSet::new();
    for path in repo.files.iter().filter(|path| is_code(path)) {
        let Some(app) = apps.owner(path) else {
            if by_path(repo, ".", path).is_none() {
                loose.insert(path.clone());
            }
            continue;
        };
        let code = Code {
            app,
            plan: reason(repo, apps, app, path),
        };
        plan.insert(path.clone(), code);
    }
    (plan, loose)
}

/// True for a virtual environment.
fn is_environment(repo: &Repo<'_>, folder: &str, name: &str) -> bool {
    repo.has(&in_folder(folder, "pyvenv.cfg"))
        || (matches!(name, "venv" | "env" | "virtualenv")
            && (repo.has_folder(&in_folder(folder, "lib"))
                || repo.has_folder(&in_folder(folder, "Lib"))))
}

/// The reason of a name of a folder at any depth below `base` (32b).
pub(crate) fn by_folder(repo: &Repo<'_>, base: &str, path: &str) -> Option<LeftOutReason> {
    let names = folders_below(base, path);
    let lower: Vec<String> = names.iter().map(|name| name.to_ascii_lowercase()).collect();
    let any = |list: &[&str]| lower.iter().any(|name| list.contains(&name.as_str()));
    let mut folder = base.to_owned();
    let environment = names.iter().any(|name| {
        folder = in_folder(&folder, name);
        is_environment(repo, &folder, name)
    });
    if environment || any(&THIRD_PARTY) || names.iter().any(|name| name.starts_with('.')) {
        Some(LeftOutReason::ThirdParty)
    } else if any(&TESTS) || lower.iter().any(|name| name.starts_with("test-")) {
        Some(LeftOutReason::Tests)
    } else if any(&EXAMPLES)
        || any(&DOCUMENTS)
        || names.iter().any(|name| name.contains("{{"))
        || (any(&["templates", "cookiecutter"]) && !is_python(path))
    {
        Some(LeftOutReason::Examples)
    } else if is_notebook(path) && is_translated(repo, base, &names) {
        Some(LeftOutReason::Built)
    } else if any(&["migrations"]) || is_alembic(repo, path) {
        Some(LeftOutReason::Scripts)
    } else {
        None
    }
}

/// True for a copy in another language: below `translations/`, in a folder
/// whose name is the code of a language (`fr`, `pt-br`) and that has others
/// beside it (32g).
fn is_translated(repo: &Repo<'_>, base: &str, names: &[&str]) -> bool {
    let code = |name: &str| {
        let mut parts = name.split(['-', '_']);
        parts.next().is_some_and(|first| first.len() == 2)
            && parts.all(|part| (2..=4).contains(&part.len()))
            && name.is_ascii()
    };
    let Some(at) = names.iter().position(|name| *name == "translations") else {
        return false;
    };
    let above = names[..=at]
        .iter()
        .fold(base.to_owned(), |folder, name| in_folder(&folder, name));
    let start = format!("{above}/");
    let first = repo.files.partition_point(|file| *file < start);
    let languages: BTreeSet<&str> = repo.files[first..]
        .iter()
        .map_while(|file| file.strip_prefix(&start)?.split_once('/'))
        .map(|(language, _)| language)
        .filter(|language| code(language))
        .collect();
    languages.len() > 1 && names.get(at + 1).is_some_and(|name| code(name))
}

/// True for the revisions of Alembic: `versions/` beside an `env.py`, and
/// that `env.py`.
fn is_alembic(repo: &Repo<'_>, path: &str) -> bool {
    let folder = folder_of(path);
    let above = folder_of(folder);
    (file_name(folder) == "versions" && repo.has(&in_folder(above, "env.py")))
        || (file_name(path) == "env.py" && repo.has_folder(&in_folder(folder, "versions")))
}

/// The reason of the name of a file.
fn by_name(name: &str) -> Option<LeftOutReason> {
    let test = (name.starts_with("test_") && name.ends_with(".py"))
        || name.ends_with("_test.py")
        || matches!(name, "test.py" | "tests.py" | "conftest.py");
    if test {
        Some(LeftOutReason::Tests)
    } else if name.ends_with("_pb2.py") || name.ends_with("_pb2_grpc.py") || name == "_version.py" {
        Some(LeftOutReason::Generated)
    } else {
        None
    }
}

/// The reason of the path of a code file from a base folder, with the
/// folders that count only directly in it.
pub(crate) fn by_path(repo: &Repo<'_>, base: &str, path: &str) -> Option<LeftOutReason> {
    if let Some(reason) = by_folder(repo, base, path) {
        return Some(reason);
    }
    let names = folders_below(base, path);
    let first = names.first().copied().unwrap_or_default();
    if SCRIPTS.contains(&first) {
        Some(LeftOutReason::Scripts)
    } else if BENCHMARKS.contains(&first) {
        Some(LeftOutReason::Benchmarks)
    } else if matches!(first, "build" | "dist") {
        Some(LeftOutReason::Built)
    } else if names.is_empty() && TOOLS.contains(&file_name(path)) {
        Some(LeftOutReason::Configuration)
    } else {
        by_name(file_name(path))
    }
}

/// The plan of one code file of an App by its path.
fn reason(repo: &Repo<'_>, apps: &Apps, at: usize, path: &str) -> Plan {
    let app = &apps.list[at];
    if let Some(only) = &app.only
        && !only.iter().any(|folder| at_or_below(folder, path))
    {
        return Plan::Outside;
    }
    if let Some(reason) = by_path(repo, &app.folder, path) {
        return Plan::Left(reason);
    }
    let name = file_name(path);
    let of_django = !app.manage.is_empty()
        && (matches!(name, "wsgi.py" | "asgi.py") || app.manage.iter().any(|file| file == path));
    let setup = name == "setup.py"
        && app.source == Source::Project
        && folder_of(path) == app.folder.as_str();
    if of_django || setup {
        return Plan::Left(LeftOutReason::Configuration);
    }
    Plan::Kept
}

/// The plan of a file in a folder that `INSTALLED_APPS` names: the names of
/// the folders down to it do not count (32b).
pub(crate) fn of_installed(repo: &Repo<'_>, folder: &str, path: &str) -> Plan {
    let reason = by_folder(repo, folder, path).or_else(|| by_name(file_name(path)));
    reason.map_or(Plan::Kept, Plan::Left)
}

#[cfg(test)]
mod tests;
