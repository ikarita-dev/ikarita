//! A package from its `Cargo.toml` and the one of its workspace (04a, "The
//! package"): the values that it takes from the workspace, and its
//! dependencies.

use std::ops::Range;

use ikarita_model::Place;
use toml_edit::{Item, TableLike};

use super::manifests::{Manifest, either, texts};
use super::paths::Paths;
use super::require::requirement;
use super::targets::{Of, targets};
use super::{Dependency, Package, join};

/// The tables of dependencies, and true for the ones of the program.
const DEPENDENCIES: [([&str; 2], bool); 3] = [
    (["dependencies", "dependencies"], true),
    (["dev-dependencies", "dev_dependencies"], false),
    (["build-dependencies", "build_dependencies"], false),
];

/// A manifest in its folder.
#[derive(Clone, Copy)]
pub(super) struct At<'a> {
    pub folder: &'a str,
    pub manifest: &'a Manifest,
}

/// The package of a manifest, `None` when it has none.
pub(super) fn package(own: At<'_>, root: Option<At<'_>>, paths: &Paths) -> Option<Package> {
    let table = own.manifest.package()?;
    let name = table.get("name")?.as_str()?;
    let shared = root.and_then(|root| root.manifest.table(&["workspace", "package"]));
    let value = |key: &str| {
        let item = table.get(key)?;
        if from_workspace(item) {
            return shared?.get(key)?.as_str();
        }
        item.as_str()
    };
    Some(Package {
        name: name.to_owned(),
        manifest: join(own.folder, "Cargo.toml"),
        description: value("description").map(str::to_owned),
        targets: targets(&Of {
            manifest: own.manifest,
            package: table,
            paths,
            folder: own.folder,
            name,
            // A manifest that names no edition has the first one.
            edition_2015: match table.get("edition") {
                Some(_) => value("edition") == Some("2015"),
                None => true,
            },
        }),
        dependencies: dependencies(own, root, paths),
    })
}

fn from_workspace(item: &Item) -> bool {
    item.as_table_like()
        .and_then(|table| table.get("workspace")?.as_bool())
        == Some(true)
}

/// The dependencies in the order of `cargo`: the tables of the package, then
/// the ones of each platform; the keys of a table in byte order.
pub(super) fn dependencies(own: At<'_>, root: Option<At<'_>>, paths: &Paths) -> Vec<Dependency> {
    let mut tables = vec![own.manifest.top()];
    if let Some(platforms) = own.manifest.table(&["target"]) {
        let mut named: Vec<(&str, &Item)> = platforms.iter().collect();
        named.sort_by_key(|(name, _)| *name);
        tables.extend(named.iter().filter_map(|(_, item)| item.as_table_like()));
    }
    let shared = root.and_then(|root| {
        let table = root.manifest.table(&["workspace", "dependencies"])?;
        Some((root, table))
    });
    let mut made = Vec::new();
    for table in tables {
        for (keys, normal) in DEPENDENCIES {
            let Some(table) = either(table, &keys).and_then(Item::as_table_like) else {
                continue;
            };
            let mut named: Vec<(&str, &Item)> = table.iter().collect();
            named.sort_by_key(|(name, _)| *name);
            for (key, item) in named {
                let one = One {
                    key,
                    item,
                    normal,
                    at: own,
                };
                made.push(one.dependency(shared, paths));
            }
        }
    }
    made
}

/// One entry of a table of dependencies, in the file that says it.
#[derive(Clone, Copy)]
struct One<'a> {
    key: &'a str,
    item: &'a Item,
    normal: bool,
    at: At<'a>,
}

impl<'a> One<'a> {
    fn dependency(self, shared: Option<(At<'a>, &'a dyn TableLike)>, paths: &Paths) -> Dependency {
        if !from_workspace(self.item) {
            return self.written(paths);
        }
        // With no line in the workspace, only the name is known.
        let said = shared.and_then(|(at, table)| {
            let item = table.get(self.key)?;
            Some(One { item, at, ..self })
        });
        let mut made = said.map_or_else(
            || Dependency {
                name: self.key.to_owned(),
                normal: self.normal,
                rename: None,
                folder: None,
                missing: None,
                req: requirement(None),
                features: Vec::new(),
            },
            |said| said.written(paths),
        );
        made.features.extend(self.features());
        made
    }

    fn table(&self) -> Option<&'a dyn TableLike> {
        self.item.as_table_like()
    }

    fn features(&self) -> impl Iterator<Item = String> + use<> {
        let features = self.table().and_then(|table| table.get("features"));
        texts(features).into_iter().map(|(feature, _)| feature)
    }

    fn written(self, paths: &Paths) -> Dependency {
        let of = |key: &str| self.table()?.get(key)?.as_str();
        let version = self.item.as_str().or_else(|| of("version"));
        let package = of("package");
        // A path from a named base (`base = "x"`) is not known.
        let path = of("path").filter(|_| of("base").is_none());
        let folder = path.and_then(|path| {
            paths
                .package(self.at.folder, path)
                .or_else(|| paths.from(self.at.folder, path))
        });
        let missing = folder
            .as_deref()
            .is_some_and(|folder| !paths.lists(&join(folder, "Cargo.toml")))
            .then(|| self.place());
        Dependency {
            name: package.unwrap_or(self.key).to_owned(),
            normal: self.normal,
            rename: package.map(|_| self.key.to_owned()),
            folder,
            missing,
            req: requirement(version),
            features: self.features().collect(),
        }
    }

    fn place(&self) -> Place {
        let span: Option<Range<usize>> = self
            .table()
            .and_then(|table| table.get("path")?.span())
            .or_else(|| self.item.span());
        Place {
            path: join(self.at.folder, "Cargo.toml"),
            line: self.at.manifest.line(span),
        }
    }
}
