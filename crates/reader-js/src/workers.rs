//! The Wrangler files, as the TypeScript and JavaScript reader reads them
//! (19a): by the rules of 06a for the files and their order of preference,
//! and only the keys `main` and the served folder of each scope. The
//! reader reads them itself, because no reader reads the facts of another
//! one (D78). A file that cannot be read gives nothing here: the Wrangler
//! reader stops the tool for it (06a).

use std::collections::BTreeMap;

use crate::manifest::{LIMIT, json, text};
use crate::paths::{file_name, folder_of, join};

/// The names of a Wrangler file, in the order of preference (06a).
const NAMES: [&str; 3] = ["wrangler.json", "wrangler.jsonc", "wrangler.toml"];

/// The folders that the Wrangler reader skips besides those of 03a.
const SKIPPED: [&str; 7] = [
    "testdata",
    "node_modules",
    "target",
    "vendor",
    "tests",
    "examples",
    "benches",
];

/// One Wrangler file: its path, and the paths from the root of the `main`
/// and of the served folder of each scope.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Worker {
    pub path: String,
    pub mains: Vec<String>,
    pub served: Vec<String>,
}

impl Worker {
    /// The folder of the file.
    pub(crate) fn folder(&self) -> &str {
        folder_of(&self.path)
    }
}

/// The Wrangler file of each folder, in byte order of path (06a).
pub(crate) fn chosen(files: &[String]) -> Vec<&str> {
    let mut folders: BTreeMap<&str, &str> = BTreeMap::new();
    for path in files {
        let rank = |path: &str| NAMES.iter().position(|name| *name == file_name(path));
        let Some(own) = rank(path) else {
            continue;
        };
        let mut names: Vec<&str> = path.split('/').collect();
        names.pop();
        if names
            .iter()
            .any(|name| name.starts_with('.') || SKIPPED.contains(name))
        {
            continue;
        }
        folders
            .entry(folder_of(path))
            .and_modify(|best| {
                if rank(best).is_some_and(|best| own < best) {
                    *best = path;
                }
            })
            .or_insert(path);
    }
    let mut paths: Vec<&str> = folders.into_values().collect();
    paths.sort_unstable();
    paths
}

/// The keys of one scope: `main` and the served folder, as written.
#[derive(Clone, Debug, Default)]
struct Scope {
    main: Option<String>,
    served: Option<String>,
}

/// The Worker of a Wrangler file, from its bytes.
pub(crate) fn worker(path: &str, bytes: &[u8]) -> Worker {
    let scopes = if path.ends_with(".toml") {
        toml_scopes(bytes)
    } else {
        json_scopes(bytes)
    };
    let mut worker = Worker {
        path: path.to_owned(),
        ..Worker::default()
    };
    let folder = folder_of(path);
    let top = scopes.first().cloned().unwrap_or_default();
    for scope in &scopes {
        // An environment takes `main` and `assets` of the top level (19d).
        let main = scope.main.as_ref().or(top.main.as_ref());
        let served = scope.served.as_ref().or(top.served.as_ref());
        worker
            .mains
            .extend(main.and_then(|main| join(folder, main)));
        worker
            .served
            .extend(served.and_then(|served| join(folder, served)));
    }
    worker.mains.sort();
    worker.mains.dedup();
    worker.served.sort();
    worker.served.dedup();
    worker
}

/// The scopes of a JSON or JSONC file: the top level, then each
/// environment.
fn json_scopes(bytes: &[u8]) -> Vec<Scope> {
    let Some(top) = json(bytes) else {
        return Vec::new();
    };
    let scope = |node: &ikarita_jsonc::Node| Scope {
        main: node
            .member("main")
            .and_then(|m| text(&m.node))
            .map(str::to_owned),
        served: [
            node.member("assets")
                .and_then(|a| a.node.member("directory")),
            node.member("pages_build_output_dir"),
            node.member("site").and_then(|s| s.node.member("bucket")),
        ]
        .into_iter()
        .flatten()
        .find_map(|m| text(&m.node))
        .map(str::to_owned),
    };
    let mut scopes = vec![scope(&top)];
    if let Some(env) = top.member("env").and_then(|env| env.node.members()) {
        scopes.extend(env.iter().map(|member| scope(&member.node)));
    }
    scopes
}

/// The scopes of a TOML file.
fn toml_scopes(bytes: &[u8]) -> Vec<Scope> {
    let Some(text) = (bytes.len() <= LIMIT)
        .then(|| std::str::from_utf8(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)).ok())
        .flatten()
    else {
        return Vec::new();
    };
    let Ok(document) = toml_edit::Document::parse(text) else {
        return Vec::new();
    };
    let table = document.as_table();
    let scope = |table: &dyn toml_edit::TableLike| Scope {
        main: table
            .get("main")
            .and_then(toml_edit::Item::as_str)
            .map(str::to_owned),
        served: [
            table
                .get("assets")
                .and_then(toml_edit::Item::as_table_like)
                .and_then(|a| a.get("directory")),
            table.get("pages_build_output_dir"),
            table
                .get("site")
                .and_then(toml_edit::Item::as_table_like)
                .and_then(|s| s.get("bucket")),
        ]
        .into_iter()
        .flatten()
        .find_map(toml_edit::Item::as_str)
        .map(str::to_owned),
    };
    let mut scopes = vec![scope(table)];
    if let Some(env) = table.get("env").and_then(toml_edit::Item::as_table_like) {
        for (_, item) in env.iter() {
            if let Some(env) = item.as_table_like() {
                scopes.push(scope(env));
            }
        }
    }
    scopes
}

#[cfg(test)]
mod tests;
