//! The targets of a package (04a, "The targets"): the library, the `bin`
//! targets and the files of the others, from the `Cargo.toml` and from the
//! files that are there, with the rules of `cargo`.

use std::collections::{BTreeMap, BTreeSet};

use toml_edit::{Item, TableLike};

use super::manifests::{Manifest, either, tables, texts};
use super::paths::Paths;
use super::{Kind, Target};

/// The kinds of targets that are not the library: the key of the table, the
/// folder, and the key of `[package]` that stops the search.
const KINDS: [(&str, &str, &str); 4] = [
    ("bin", "src/bin", "autobins"),
    ("example", "examples", "autoexamples"),
    ("test", "tests", "autotests"),
    ("bench", "benches", "autobenches"),
];

/// A package while its targets are searched.
pub(super) struct Of<'a> {
    pub manifest: &'a Manifest,
    pub package: &'a dyn TableLike,
    pub paths: &'a Paths,
    /// The folder of the package.
    pub folder: &'a str,
    pub name: &'a str,
    pub edition_2015: bool,
}

/// The targets, the library first.
pub(super) fn targets(of: &Of<'_>) -> Vec<Target> {
    let mut made: Vec<Target> = of.library().into_iter().collect();
    let library = made.len() == 1;
    for kind in KINDS {
        made.extend(of.of_kind(kind, library));
    }
    made.extend(of.build_scripts());
    made
}

impl Of<'_> {
    fn is_there(&self, written: &str) -> bool {
        self.paths.target(self.folder, written).is_some()
    }

    fn target(
        &self,
        kind: Kind,
        name: &str,
        written: &str,
        table: Option<&dyn TableLike>,
    ) -> Target {
        let edition = table.and_then(|table| table.get("edition")?.as_str());
        Target {
            kind,
            name: name.to_owned(),
            // A path that is not there, or outside the tree, has no file.
            root: self
                .paths
                .target(self.folder, written)
                .or_else(|| self.paths.from(self.folder, written)),
            edition_2015: edition.map_or(self.edition_2015, |edition| edition == "2015"),
        }
    }

    fn library(&self) -> Option<Target> {
        const FILE: &str = "src/lib.rs";
        let table = self.manifest.table(&["lib"]);
        let search = self.package.get("autolib").and_then(Item::as_bool) != Some(false);
        if table.is_none() && !(search && self.is_there(FILE)) {
            return None;
        }
        let name = table
            .and_then(|table| table.get("name")?.as_str())
            .map_or_else(|| self.name.replace('-', "_"), str::to_owned);
        let old = format!("src/{name}.rs");
        let path = table
            .and_then(|table| table.get("path")?.as_str())
            .unwrap_or_else(|| {
                if self.edition_2015 && !self.is_there(FILE) && self.is_there(&old) {
                    &old
                } else {
                    FILE
                }
            });
        let macros = table
            .and_then(|table| either(table, &["proc-macro", "proc_macro"])?.as_bool())
            .unwrap_or_default();
        let types = table.and_then(|table| either(table, &["crate-type", "crate_type"]));
        let cdylib = !macros && texts(types).iter().any(|(kind, _)| kind == "cdylib");
        Some(self.target(Kind::Library { cdylib }, &name, path, table))
    }

    /// The targets that the files give: `<folder>/<name>.rs` and
    /// `<folder>/<name>/main.rs`, and `src/main.rs` with the name of the
    /// package.
    fn found(&self, kind: &str, folder: &str) -> BTreeMap<String, String> {
        let mut found = BTreeMap::new();
        if kind == "bin" && self.is_there("src/main.rs") {
            found.insert(self.name.to_owned(), "src/main.rs".to_owned());
        }
        for name in self.paths.names(self.folder, folder) {
            if name.starts_with('.') {
                continue;
            }
            let (target, path) = match name.strip_suffix(".rs") {
                Some(target) if self.is_there(&format!("{folder}/{name}")) => {
                    (target.to_owned(), format!("{folder}/{name}"))
                }
                _ => (name.clone(), format!("{folder}/{name}/main.rs")),
            };
            if self.is_there(&path) {
                found.entry(target).or_insert(path);
            }
        }
        found
    }

    fn of_kind(&self, (key, folder, search): (&str, &str, &str), library: bool) -> Vec<Target> {
        let kind = || {
            if key == "bin" {
                Kind::Binary
            } else {
                Kind::Other
            }
        };
        let found = self.found(key, folder);
        let declared = tables(self.manifest.top().get(key));
        let search = self
            .package
            .get(search)
            .and_then(Item::as_bool)
            // The edition 2015 does not search beside a table.
            .unwrap_or(!self.edition_2015 || declared.is_empty());
        let mut names = BTreeSet::new();
        let mut made = Vec::new();
        for table in declared {
            let Some(name) = table.get("name").and_then(Item::as_str) else {
                continue;
            };
            let path = match table.get("path").and_then(Item::as_str) {
                Some(path) => path.to_owned(),
                None => found
                    .get(name)
                    .cloned()
                    .or_else(|| self.old_binary(key, name, library))
                    .unwrap_or_else(|| format!("{folder}/{name}.rs")),
            };
            names.insert(name.to_owned());
            made.push(self.target(kind(), name, &path, Some(table)));
        }
        if search {
            for (name, path) in &found {
                let target = self.target(kind(), name, path, None);
                let used = made.iter().any(|other| other.root == target.root);
                if !names.contains(name) && !used {
                    made.push(target);
                }
            }
        }
        made
    }

    /// The file of a `[[bin]]` with no path in the edition 2015.
    fn old_binary(&self, key: &str, name: &str, library: bool) -> Option<String> {
        if key != "bin" || !self.edition_2015 {
            return None;
        }
        let own = (!library).then(|| format!("src/{name}.rs"));
        own.into_iter()
            .chain(["src/main.rs".to_owned(), "src/bin/main.rs".to_owned()])
            .find(|path| self.is_there(path))
    }

    fn build_scripts(&self) -> Vec<Target> {
        const FILE: &str = "build.rs";
        let build = self.package.get("build");
        let paths = match build.and_then(Item::as_bool) {
            Some(true) => vec![FILE.to_owned()],
            Some(false) => Vec::new(),
            None => match build.and_then(Item::as_str) {
                Some(path) => vec![path.to_owned()],
                None if build.is_some() => texts(build).into_iter().map(|(path, _)| path).collect(),
                None if self.is_there(FILE) => vec![FILE.to_owned()],
                None => Vec::new(),
            },
        };
        paths
            .iter()
            .map(|path| self.target(Kind::Other, "build", path, None))
            .collect()
    }
}
