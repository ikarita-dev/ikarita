//! The folders that compiled code reads or serves (28a, "The second release"): from the calls of a Go or a Rust file to the paths that it reads, the folders that it serves, and the entries of a path that the map cannot know.
//!
//! The Go reader and the Rust reader give each call with the folders where
//! its path can start. The rules after that are the same for both: which
//! folder it is, and which folder is no content.

use std::collections::{BTreeMap, HashSet};

use crate::boundary::ServedFact;
use crate::folder_part::{FOLDER_NOT_FIXED, ReadFact};
use crate::map::{NotLookedFor, Place};
use crate::repo_path::{file_name, folder_of, folders_below, in_folder, is_skipped, join};
use crate::stable_name::StableName;

/// The entry of a served folder whose path is not a fixed text (28a, D718).
pub const SERVED_NOT_FIXED: &str =
    "static folders that the code names by a path that is not a fixed text";

/// The entry of a path that starts at the folder where the program runs,
/// when two folders of the repository fit (28a, D714).
pub const TWO_FOLDERS: &str =
    "folders that the code names by a path that fits two places of the repository";

/// The entry of a served folder that is not in the repository and that no
/// website of the map builds (28a, D716).
pub const SERVED_NOT_HERE: &str =
    "folders that the code serves or holds and that are not in the repository";

/// The entry of a served folder that holds code of the map, so it is no
/// static folder (28a, D715).
pub const SERVED_WITH_CODE: &str = "folders that the code serves and that hold code of the map";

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
const NOT_SERVED: [&str; 8] = [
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

/// What a call does with its folder.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum FolderUse {
    /// The code reads a file or a folder.
    Read,
    /// The code sends the files of the folder to the browser, at this path
    /// when the code says it by a fixed text.
    Serve(Option<String>),
    /// The build puts the folder in the program, and the code does not say
    /// what it is for: its files decide.
    Hold,
}

/// One call of a kept file that names a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderCall {
    /// The part that holds the call.
    pub from: StableName,
    pub file: String,
    pub line: u32,
    /// The folders where the path can start, the most usual first. A path
    /// that the build resolves has one.
    pub starts: Vec<String>,
    /// The fixed path, or its fixed start.
    pub path: String,
    /// True when the code adds names to the fixed start.
    pub open: bool,
    pub used: FolderUse,
}

/// The facts of the calls of one reader.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FolderFacts {
    pub reads: Vec<ReadFact>,
    pub served: Vec<ServedFact>,
    pub entries: Vec<NotLookedFor>,
}

/// The files of the repository, and the folders that hold a file that is
/// not hidden.
struct Listed<'a> {
    files: &'a [String],
    folders: HashSet<&'a str>,
}

fn extension(path: &str) -> String {
    let name = file_name(path);
    let end = name.rsplit_once('.').map_or("", |(_, end)| end);
    end.to_ascii_lowercase()
}

/// The names of the folder and of each folder above it.
fn has_name(folder: &str, names: &[&str]) -> bool {
    folder
        .split('/')
        .any(|name| names.contains(&name.to_ascii_lowercase().as_str()))
}

impl<'a> Listed<'a> {
    fn new(files: &'a [String]) -> Self {
        let mut folders = HashSet::new();
        for path in files.iter().filter(|p| !file_name(p).starts_with('.')) {
            let mut folder = folder_of(path);
            while folders.insert(folder) && folder != "." {
                folder = folder_of(folder);
            }
        }
        Listed { files, folders }
    }

    fn is_file(&self, path: &str) -> bool {
        self.files
            .binary_search_by(|file| file.as_str().cmp(path))
            .is_ok()
    }

    fn has(&self, path: &str) -> bool {
        self.folders.contains(path) || self.is_file(path)
    }

    /// The files of a folder that are not hidden, at any depth.
    fn below(&self, folder: &str) -> impl Iterator<Item = &'a String> {
        let start = format!("{folder}/");
        let from = self.files.partition_point(|path| *path < start);
        self.files[from..]
            .iter()
            .take_while(move |path| path.starts_with(&start))
            .filter(|path| !file_name(path).starts_with('.'))
    }

    /// How many folders of the path are in the repository.
    fn known(&self, path: &str) -> usize {
        let mut folder = path;
        while folder != "." && !self.folders.contains(folder) {
            folder = folder_of(folder);
        }
        folders_below(".", &in_folder(folder, "x")).len()
    }

    /// True when a read of the path is a read of content (28a, D717).
    fn is_content(&self, path: &str) -> bool {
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

/// The place of a call in the repository.
enum Found {
    Here(String),
    /// Two places fit, and one of them is content or not.
    Two {
        content: bool,
    },
    /// Not in the repository: the place where it would be.
    Not(Option<String>),
}

fn find(listed: &Listed<'_>, call: &FolderCall) -> Found {
    if call.path.starts_with('/') {
        return Found::Not(None);
    }
    let mut places: Vec<(&String, String)> = Vec::new();
    for start in &call.starts {
        if let Some(place) = join(start, &call.path)
            && places.iter().all(|(_, other)| *other != place)
        {
            places.push((start, place));
        }
    }
    let here: Vec<&String> = places
        .iter()
        .map(|(_, place)| place)
        .filter(|place| listed.has(place))
        .collect();
    match here.as_slice() {
        [place] => Found::Here((*place).clone()),
        [_, _, ..] => Found::Two {
            content: here.iter().any(|place| listed.is_content(place)),
        },
        [] => {
            // The place with the most known folders of the path; the most
            // usual start when they are equal.
            let mut best: Option<(isize, String)> = None;
            for (start, place) in places {
                let own = folders_below(".", &in_folder(start, "x")).len();
                let known = listed.known(&place).cast_signed() - own.cast_signed();
                if best.as_ref().is_none_or(|(most, _)| known > *most) {
                    best = Some((known, place));
                }
            }
            Found::Not(best.map(|(_, place)| place))
        }
    }
}

/// The facts of the calls (28a): each path that the code reads, each folder
/// that it serves, at its lowest line, and the entries of the paths that
/// the map cannot know. `files` are the files of the tree, sorted.
#[must_use]
pub fn folder_facts(files: &[String], calls: &[FolderCall]) -> FolderFacts {
    let listed = Listed::new(files);
    let mut reads: BTreeMap<(&StableName, String, bool, &str), u32> = BTreeMap::new();
    let mut served: BTreeMap<(&str, String, Option<String>), (u32, &str)> = BTreeMap::new();
    let mut entries: BTreeMap<(&'static str, &str), u32> = BTreeMap::new();
    for call in calls {
        let file = call.file.as_str();
        let found = find(&listed, call);
        let mut used = call.used.clone();
        if used == FolderUse::Hold {
            // A file that a build writes, for example `data.bin`.
            if matches!(found, Found::Not(_)) && file_name(&call.path).contains('.') {
                continue;
            }
            used = match &found {
                Found::Here(place) if !holds_browser_files(&listed, place) => FolderUse::Read,
                _ => FolderUse::Serve(None),
            };
        }
        let mut entry = |text: &'static str| {
            let line = entries.entry((text, file)).or_insert(call.line);
            *line = (*line).min(call.line);
        };
        match (used, found) {
            // A program that reads the folder where it runs reads no content.
            (FolderUse::Read, Found::Two { content })
                if !content || matches!(call.path.as_str(), "" | "." | "./") => {}
            (_, Found::Two { .. }) => entry(TWO_FOLDERS),
            (FolderUse::Serve(_), Found::Not(None)) => entry(SERVED_NOT_HERE),
            (FolderUse::Serve(at), Found::Here(place) | Found::Not(Some(place))) => {
                let folder = if listed.is_file(&place) {
                    folder_of(&place).to_owned()
                } else {
                    place
                };
                if folder == "." {
                    entry(SERVED_WITH_CODE);
                    continue;
                }
                if has_name(&folder, &NOT_SERVED) {
                    continue;
                }
                let item = served
                    .entry((file, folder, at))
                    .or_insert((call.line, &call.path));
                if call.line < item.0 {
                    *item = (call.line, &call.path);
                }
            }
            (_, Found::Here(place)) if listed.is_content(&place) => {
                let line = reads
                    .entry((&call.from, place, call.open, file))
                    .or_insert(call.line);
                *line = (*line).min(call.line);
            }
            _ => {}
        }
    }
    FolderFacts {
        reads: reads
            .into_iter()
            .map(|((from, path, open, file), line)| ReadFact {
                from: from.clone(),
                path,
                open,
                place: Place::line(file, line),
            })
            .collect(),
        served: served
            .into_iter()
            .map(|((file, to_path, served_at), (line, name))| ServedFact {
                from_path: file.to_owned(),
                to_path,
                place: Place::line(file, line),
                name: name.trim_end_matches('/').to_owned(),
                served_at,
            })
            .collect(),
        entries: entries
            .into_iter()
            .map(|((text, file), line)| folder_entry(text, file, line))
            .collect(),
    }
}

fn holds_browser_files(listed: &Listed<'_>, folder: &str) -> bool {
    listed.below(folder).any(|path| {
        file_name(path) == "index.html" || BROWSER_FILES.contains(&extension(path).as_str())
    })
}

/// The entry of a path that is not a fixed text, at the first call of a
/// file.
#[must_use]
pub fn not_fixed(serves: bool, file: &str, line: u32) -> NotLookedFor {
    let text = if serves {
        SERVED_NOT_FIXED
    } else {
        FOLDER_NOT_FIXED
    };
    folder_entry(text, file, line)
}

fn folder_entry(text: &str, file: &str, line: u32) -> NotLookedFor {
    NotLookedFor {
        text: text.to_owned(),
        place: Some(Place::line(file, line)),
    }
}

/// The fixed start of a path that goes on with a name that is not fixed:
/// its last whole folder (`content/post-` gives `content`).
#[must_use]
pub fn whole_folder(start: &str) -> &str {
    match start.rsplit_once('/') {
        Some(("", _)) => "/",
        Some((folder, _)) => folder,
        None => ".",
    }
}

#[cfg(test)]
mod tests;
