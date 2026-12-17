//! The entry files of an App (19b, "An import brings a file back" and
//! "Descriptions"): the files that run it, which are always kept, and the
//! first of them that gives the description of the App.

use crate::apps::{Apps, Owner};
use crate::paths::{folder_of, in_folder, is_code, is_html, join};
use crate::resolve::{Resolver, file_of};

/// The names of an entry file in the App folder or in its `src/`.
const NAMES: [&str; 8] = [
    "index",
    "main",
    "server",
    "app",
    "worker",
    "middleware",
    "instrumentation",
    "proxy",
];

/// The extensions of a code file, in the order of the reader.
const EXTENSIONS: [&str; 8] = ["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"];

/// The entry files of the App `at`. In the order of the description:
/// the `main` of a Wrangler file that runs it; the files of
/// `exports["."]`, `module`, `main`, then the first `bin`; the first
/// `<script src>` of its `index.html`; `index`, `main`, `server` or `app`,
/// first in `src/`, then in the App folder. Then the other entry files:
/// each other `exports` and `bin` target, each other `<script src>`, and
/// the other names.
pub(crate) fn entry_files(resolver: &mut Resolver<'_, '_, '_>, at: usize) -> Entries {
    let repo = resolver.repo;
    let apps: &Apps = resolver.apps;
    let folder = apps.list[at].folder.clone();
    let mine = |path: &str| apps.owner(repo, path) == Owner::App(at);
    let mut found: Vec<String> = Vec::new();
    for worker in &repo.workers {
        found.extend(
            worker
                .mains
                .iter()
                .filter(|m| repo.has(m) && is_code(m) && mine(m))
                .cloned(),
        );
    }
    let package = repo.packages.get(folder.as_str());
    if let Some(package) = package {
        let mut first: Vec<String> = Vec::new();
        if let Some(exports) = &package.exports {
            first.extend(exports.find(".").unwrap_or_default());
        }
        first.extend(
            ["module", "main"]
                .iter()
                .filter_map(|k| package.field(k).map(str::to_owned)),
        );
        first.extend(package.bin.first().cloned());
        for target in first {
            found.extend(resolver.package_file(&folder, &[target]));
        }
    }
    let index = in_folder(&folder, "index.html");
    found.extend(scripts_of(resolver, &index, &folder).into_iter().take(1));
    for base in [in_folder(&folder, "src"), folder.clone()] {
        for name in &NAMES[..4] {
            found.extend(named(resolver, &base, name));
        }
    }
    let first = clean(found.clone(), &mine);
    if let Some(package) = package {
        let mut others: Vec<String> = Vec::new();
        if let Some(exports) = &package.exports {
            others.extend(
                exports
                    .keys
                    .iter()
                    .flat_map(|(_, targets)| targets.iter().cloned()),
            );
        }
        others.extend(package.bin.iter().cloned());
        for target in others {
            found.extend(resolver.package_file(&folder, &[target]));
        }
    }
    let pages: Vec<&str> = repo
        .scripts
        .keys()
        .copied()
        .filter(|path| is_html(path) && mine(path))
        .collect();
    for page in pages {
        found.extend(scripts_of(resolver, page, &folder));
    }
    for base in [in_folder(&folder, "src"), folder.clone()] {
        for name in &NAMES {
            found.extend(named(resolver, &base, name));
        }
    }
    Entries {
        first,
        all: clean(found, &mine).into_iter().collect(),
    }
}

/// The entry files of an App.
#[derive(Clone, Debug, Default)]
pub(crate) struct Entries {
    /// In the order of the description (19b).
    pub first: Vec<String>,
    /// Each entry file: always kept.
    pub all: std::collections::HashSet<String>,
}

/// The code files of the App, each one time, in their order.
fn clean(mut found: Vec<String>, mine: &dyn Fn(&str) -> bool) -> Vec<String> {
    found.retain(|path| is_code(path) && mine(path));
    let mut seen = std::collections::HashSet::new();
    found.retain(|path| seen.insert(path.clone()));
    found
}

/// The code files that the `<script src>` of one HTML file loads: a path
/// from its folder, or from the App folder with a `/` at its start.
fn scripts_of(resolver: &Resolver<'_, '_, '_>, page: &str, folder: &str) -> Vec<String> {
    let repo = resolver.repo;
    repo.scripts
        .get(page)
        .into_iter()
        .flatten()
        .filter_map(|src| match src.strip_prefix('/') {
            Some(rest) => join(folder, rest),
            None => join(folder_of(page), src),
        })
        .filter(|path| repo.has(path) && is_code(path))
        .collect()
}

/// The code file with a name and a code extension, directly in a folder.
fn named(resolver: &Resolver<'_, '_, '_>, base: &str, name: &str) -> Option<String> {
    EXTENSIONS
        .iter()
        .map(|ext| in_folder(base, &format!("{name}.{ext}")))
        .find(|path| resolver.repo.has(path))
        .and_then(|path| file_of(resolver.repo, &path))
}
