//! What a folder of the repository holds, for the calls of Go and Rust code (28a, D717): which folder is no content, which one no app serves, and which one a browser reads.

use std::collections::HashSet;

use crate::repo_path::{file_name, folder_of, folders_below, in_folder, is_skipped};

/// The folders that hold no content (28a, D717): tests and examples,
/// scripts, migrations and seeds, templates, what a build writes and what
/// the app writes.
const NO_CONTENT: [&str; 33] = [
    "test",
    "tests",
    "__tests__",
    "test_data",
    "test-data",
    "fixtures",
    "example",
    "examples",
    "bench",
    "benches",
    "benchmarks",
    "script",
    "scripts",
    "migration",
    "migrations",
    "seed",
    "seeds",
    "template",
    "templates",
    "tmpl",
    "views",
    "dist",
    "build",
    "out",
    "coverage",
    "uploads",
    "cache",
    "tmp",
    "temp",
    "log",
    "logs",
    "queries",
    "sql",
];

/// The folders that no app serves from its own code.
pub(super) const NOT_SERVED: [&str; 8] = [
    "test", "tests", "fixtures", "example", "examples", "bench", "benches", "testdata",
];

/// The files that are no content: the queries of a database and the
/// templates that an engine fills.
const NO_CONTENT_FILES: [&str; 13] = [
    "sql", "tmpl", "gotmpl", "gohtml", "tpl", "j2", "jinja", "jinja2", "hbs", "tera", "askama",
    "mustache", "liquid",
];

/// The files that only a browser reads: a folder with one of them, or with
/// an `index.html`, that the program holds is a static folder.
const BROWSER_FILES: [&str; 8] = ["css", "js", "mjs", "wasm", "woff", "woff2", "ttf", "ico"];

/// The files of the repository, and the folders that hold a file that is
/// not hidden.
pub(super) struct Listed<'a> {
    files: &'a [String],
    folders: HashSet<&'a str>,
}

fn extension(path: &str) -> String {
    let name = file_name(path);
    let end = name.rsplit_once('.').map_or("", |(_, end)| end);
    end.to_ascii_lowercase()
}

/// The names of the folder and of each folder above it.
pub(super) fn has_name(folder: &str, names: &[&str]) -> bool {
    folder
        .split('/')
        .any(|name| names.contains(&name.to_ascii_lowercase().as_str()))
}

impl<'a> Listed<'a> {
    pub(super) fn new(files: &'a [String]) -> Self {
        let mut folders = HashSet::new();
        for path in files.iter().filter(|p| !file_name(p).starts_with('.')) {
            let mut folder = folder_of(path);
            while folders.insert(folder) && folder != "." {
                folder = folder_of(folder);
            }
        }
        Listed { files, folders }
    }

    pub(super) fn is_file(&self, path: &str) -> bool {
        self.files
            .binary_search_by(|file| file.as_str().cmp(path))
            .is_ok()
    }

    pub(super) fn has(&self, path: &str) -> bool {
        self.folders.contains(path) || self.is_file(path)
    }

    /// The files of a folder that are not hidden, at any depth.
    pub(super) fn below(&self, folder: &str) -> impl Iterator<Item = &'a String> {
        let start = format!("{folder}/");
        let from = self.files.partition_point(|path| *path < start);
        self.files[from..]
            .iter()
            .take_while(move |path| path.starts_with(&start))
            .filter(|path| !file_name(path).starts_with('.'))
    }

    /// How many folders of the path are in the repository.
    pub(super) fn known(&self, path: &str) -> usize {
        let mut folder = path;
        while folder != "." && !self.folders.contains(folder) {
            folder = folder_of(folder);
        }
        folders_below(".", &in_folder(folder, "x")).len()
    }

    /// True when a read of the path is a read of content (28a, D717).
    pub(super) fn is_content(&self, path: &str) -> bool {
        let is_file = self.is_file(path);
        let folder = if is_file { folder_of(path) } else { path };
        let inside = in_folder(folder, "x");
        if is_skipped(&inside) || has_name(folder, &NO_CONTENT) {
            return false;
        }
        let no_content = |path: &str| NO_CONTENT_FILES.contains(&extension(path).as_str());
        if is_file {
            !no_content(path)
        } else {
            folder == "." || self.below(folder).any(|path| !no_content(path))
        }
    }
}

pub(super) fn holds_browser_files(listed: &Listed<'_>, folder: &str) -> bool {
    listed
        .below(folder)
        .any(|path| file_name(path) == "index.html" || is_browser_file(path))
}

/// True for a file that only a browser reads (28a, D717).
#[must_use]
pub fn is_browser_file(path: &str) -> bool {
    BROWSER_FILES.contains(&extension(path).as_str())
}

/// True for a file with SQL that the code holds: a request passes it, and it
/// is no page.
#[must_use]
pub fn is_query_file(path: &str) -> bool {
    extension(path) == "sql"
}
