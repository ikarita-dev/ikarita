use toml_edit::{Document, Item, TableLike};

use super::{Manifest, Required, is_development, normal, required};
use crate::paths::{folder_of, join};

/// A TOML file with the lines of its values.
struct File<'t> {
    path: &'t str,
    text: &'t str,
}

impl File<'_> {
    fn line(&self, at: usize) -> u32 {
        let before = self.text.as_bytes().get(..at).unwrap_or_default();
        let lines = before.iter().filter(|byte| **byte == b'\n').count();
        u32::try_from(lines).map_or(u32::MAX, |lines| lines.saturating_add(1))
    }

    /// The texts of a list, each with its line.
    fn texts(&self, item: Option<&Item>) -> Vec<(String, u32)> {
        item.and_then(Item::as_array)
            .into_iter()
            .flatten()
            .filter_map(|value| {
                let at = value.span().map_or(0, |span| span.start);
                Some((value.as_str()?.to_owned(), self.line(at)))
            })
            .collect()
    }

    fn required(&self, item: Option<&Item>) -> Vec<Required> {
        self.texts(item)
            .into_iter()
            .filter_map(|(text, line)| required(&text, self.path, line))
            .collect()
    }

    /// The packages of a table of Poetry or of a `Pipfile`, and the folders
    /// that it installs by a path.
    fn table(&self, table: &dyn TableLike, manifest: &mut Manifest) {
        for (name, item) in table.iter() {
            if name == "python" {
                continue;
            }
            let at = table
                .key(name)
                .and_then(|key| key.span())
                .map_or(0, |span| span.start);
            let line = self.line(at);
            let inner = item.as_table_like();
            let key = |key: &str| inner.and_then(|table| table.get(key));
            if let Some(folder) = key("path").and_then(Item::as_str)
                && let Some(folder) = join(folder_of(self.path), folder)
            {
                manifest.locals.push((folder, self.path.to_owned(), line));
                continue;
            }
            let version = item.as_str().or_else(|| key("version")?.as_str());
            let package = Required {
                name: normal(name),
                extras: self
                    .texts(key("extras"))
                    .iter()
                    .map(|(extra, _)| normal(extra))
                    .collect(),
                version: version.filter(|v| *v != "*").map(str::to_owned),
                line,
                path: self.path.to_owned(),
            };
            if key("optional").and_then(Item::as_bool) == Some(true) {
                manifest.optional.push(package);
            } else {
                manifest.requires.push(package);
            }
        }
    }
}

/// The value at a path of keys.
fn at<'i>(table: &'i dyn TableLike, keys: &[&str]) -> Option<&'i Item> {
    let (first, rest) = keys.split_first()?;
    let item = table.get(first)?;
    if rest.is_empty() {
        return Some(item);
    }
    at(item.as_table_like()?, rest)
}

/// What a `pyproject.toml` is.
pub(crate) enum Pyproject {
    Project(Box<Manifest>),
    /// It has only the settings of tools (32a, D611).
    Tools,
    Unreadable,
}

/// The facts of a `pyproject.toml`.
pub(crate) fn pyproject(path: &str, text: &str) -> Pyproject {
    let Ok(document) = Document::parse(text) else {
        return Pyproject::Unreadable;
    };
    let table: &dyn TableLike = document.as_table();
    let file = File { path, text };
    let project = at(table, &["project"]).and_then(Item::as_table_like);
    let poetry = at(table, &["tool", "poetry"]).and_then(Item::as_table_like);
    let build = at(table, &["build-system"]).and_then(Item::as_table_like);
    if project.is_none() && poetry.is_none() && build.is_none() {
        return Pyproject::Tools;
    }
    let mut manifest = Manifest {
        path: path.to_owned(),
        package: build.is_some(),
        ..Manifest::default()
    };
    let flag = |keys: &[&str]| at(table, keys).and_then(Item::as_bool);
    if flag(&["tool", "uv", "package"]) == Some(false)
        || flag(&["tool", "poetry", "package-mode"]) == Some(false)
    {
        manifest.package = false;
    }
    for part in [project, poetry].into_iter().flatten() {
        let text = |key: &str| {
            let item = part.get(key)?;
            let line = file.line(item.span().map_or(0, |span| span.start));
            Some((item.as_str()?.to_owned(), line))
        };
        if manifest.name.is_none() {
            manifest.name = text("name").map(|(name, _)| name);
        }
        if manifest.description.is_none() {
            manifest.description =
                text("description").map(|(text, line)| (text, path.to_owned(), line));
        }
        for key in ["scripts", "gui-scripts"] {
            let table = part.get(key).and_then(Item::as_table_like);
            for (name, item) in table.map(TableLike::iter).into_iter().flatten() {
                // Poetry also writes `{ reference = "shop:main" }`.
                let inner = || item.as_table_like()?.get("reference")?.as_str();
                let target = item.as_str().or_else(inner).unwrap_or_default();
                let script = (name.to_owned(), target.to_owned());
                manifest.scripts.push(script);
            }
        }
    }
    if let Some(project) = project {
        manifest.requires = file.required(project.get("dependencies"));
        let optional = project
            .get("optional-dependencies")
            .and_then(Item::as_table_like);
        for (group, list) in optional.map(TableLike::iter).into_iter().flatten() {
            if !is_development(group) {
                manifest.optional.extend(file.required(Some(list)));
            }
        }
        manifest.dynamic = file
            .texts(project.get("dynamic"))
            .iter()
            .any(|(name, _)| name == "dependencies");
    }
    if let Some(poetry) = poetry {
        if let Some(table) = poetry.get("dependencies").and_then(Item::as_table_like) {
            file.table(table, &mut manifest);
        }
        let groups = poetry.get("group").and_then(Item::as_table_like);
        for (name, group) in groups.map(TableLike::iter).into_iter().flatten() {
            let inner = group
                .as_table_like()
                .and_then(|group| group.get("dependencies"))
                .and_then(Item::as_table_like);
            if let Some(inner) = inner.filter(|_| !is_development(name)) {
                file.table(inner, &mut manifest);
            }
        }
    }
    roots(table, &file, &mut manifest);
    let rust = build.is_some_and(|build| {
        file.texts(build.get("requires"))
            .iter()
            .any(|(text, _)| matches!(required(text, path, 0), Some(r) if matches!(r.name.as_str(), "maturin" | "setuptools-rust")))
    });
    // `setuptools-rust` also builds the Python code that setuptools finds.
    let maturin = build
        .and_then(|build| build.get("build-backend"))
        .and_then(Item::as_str)
        == Some("maturin");
    if rust && maturin {
        let text = |key: &str| {
            at(table, &["tool", "maturin", key])
                .and_then(Item::as_str)
                .map(str::to_owned)
        };
        let source = text("python-source").and_then(|folder| join(manifest.folder(), &folder));
        manifest.maturin = Some((source, text("module-name")));
    }
    Pyproject::Project(Box::new(manifest))
}

/// The folders where the module names of a project start (32c, "The
/// roots", step 1).
fn roots(table: &dyn TableLike, file: &File<'_>, manifest: &mut Manifest) {
    let text = |keys: &[&str]| at(table, keys).and_then(Item::as_str);
    let list = |keys: &[&str]| file.texts(at(table, keys));
    if let Some(root) = text(&["tool", "setuptools", "package-dir", ""]) {
        manifest.root(root);
    }
    for (root, _) in list(&["tool", "setuptools", "packages", "find", "where"]) {
        manifest.root(&root);
    }
    let packages = at(table, &["tool", "poetry", "packages"]);
    let tables = packages
        .and_then(Item::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| value.as_inline_table()?.get("from")?.as_str());
    for root in tables {
        manifest.root(root);
    }
    let wheel = ["tool", "hatch", "build", "targets", "wheel"];
    let of_wheel = |key: &'static str| {
        let mut keys = wheel.to_vec();
        keys.push(key);
        list(&keys)
    };
    for (root, _) in of_wheel("sources") {
        manifest.root(&root);
    }
    for (package, _) in of_wheel("packages") {
        manifest.root(folder_of(package.trim_end_matches('/')));
    }
    if let Some(root) = text(&["tool", "uv", "build-backend", "module-root"]) {
        manifest.root(root);
    }
    if let Some(root) = text(&["tool", "maturin", "python-source"]) {
        manifest.root(root);
    }
}

/// The packages of a `Pipfile`; `None` when it cannot be read.
pub(crate) fn pipfile(path: &str, text: &str) -> Option<Manifest> {
    let document = Document::parse(text).ok()?;
    let mut manifest = Manifest {
        path: path.to_owned(),
        ..Manifest::default()
    };
    if let Some(table) = document.get("packages").and_then(Item::as_table_like) {
        File { path, text }.table(table, &mut manifest);
    }
    Some(manifest)
}
