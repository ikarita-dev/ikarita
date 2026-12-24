use crate::parse::Setup;
use crate::paths::{folder_of, join};

mod text;
mod toml;

pub(crate) use text::{requirements, setup_cfg};
pub(crate) use toml::{Pyproject, pipfile, pyproject};

/// The largest manifest that the reader reads: the limit of a
/// `package.json` (19a).
pub(crate) const LIMIT: usize = 10_000_000;

/// One package that a manifest names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Required {
    /// The name in its normal form: lowercase, with one `-` for each run of
    /// `-`, `_` and `.`.
    pub name: String,
    pub extras: Vec<String>,
    /// The version as the file writes it.
    pub version: Option<String>,
    pub line: u32,
    /// The file that has the line.
    pub path: String,
}

/// The facts of the manifests of one folder (32a, "The files that the
/// reader reads as data").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Manifest {
    /// The first manifest of the folder.
    pub path: String,
    pub name: Option<String>,
    /// The description, its file and its line.
    pub description: Option<(String, String, u32)>,
    pub requires: Vec<Required>,
    /// The packages of the optional dependencies.
    pub optional: Vec<Required>,
    /// The folders of the repository that the manifest installs by a path,
    /// with the file and the line.
    pub locals: Vec<(String, String, u32)>,
    /// True when a build system makes a package of the project.
    pub package: bool,
    /// The commands that it installs, each with what it starts:
    /// `("shop", "shop.cli:main")`.
    pub scripts: Vec<(String, String)>,
    /// The folders where a module name starts, from the root of the
    /// repository (32c, "The roots").
    pub roots: Vec<String>,
    /// For a project that builds Rust code: the folder of its Python code
    /// and the name of its module.
    pub maturin: Option<(Option<String>, Option<String>)>,
    /// True when another file holds the dependencies.
    pub dynamic: bool,
}

impl Manifest {
    pub(crate) fn folder(&self) -> &str {
        folder_of(&self.path)
    }

    /// True when the project names the package.
    pub(crate) fn names(&self, package: &str) -> bool {
        self.requires
            .iter()
            .chain(&self.optional)
            .any(|required| required.name == package)
    }

    /// Adds a folder where a module name starts.
    fn root(&mut self, relative: &str) {
        if let Some(root) = join(self.folder(), relative)
            && !self.roots.contains(&root)
        {
            self.roots.push(root);
        }
    }

    /// Takes from a `setup.py` what the manifest does not have.
    pub(crate) fn add_setup(&mut self, path: &str, setup: &Setup) {
        self.package = true;
        self.scripts.extend(setup.scripts.iter().cloned());
        self.name = self.name.take().or_else(|| setup.name.clone());
        if self.description.is_none() {
            self.description = setup
                .description
                .clone()
                .map(|(text, line)| (text, path.to_owned(), line));
        }
        if self.requires.is_empty() {
            self.requires = setup
                .requires
                .iter()
                .filter_map(|(text, line)| required(text, path, *line))
                .collect();
        }
        if let Some(root) = &setup.root {
            self.root(root);
        }
    }
}

/// The normal form of the name of a package.
pub(crate) fn normal(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        if matches!(c, '-' | '_' | '.') {
            if !out.ends_with('-') {
                out.push('-');
            }
        } else {
            out.extend(c.to_lowercase());
        }
    }
    out
}

/// One requirement in the form of the packages of Python:
/// `name[extra] >= 1.0 ; marker`.
pub(crate) fn required(text: &str, path: &str, line: u32) -> Option<Required> {
    let text = text.split(';').next().unwrap_or_default().trim();
    let end = text
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')))
        .unwrap_or(text.len());
    let (name, rest) = text.split_at(end);
    if name.is_empty() {
        return None;
    }
    let rest = rest.trim_start();
    let (extras, rest) = match rest.strip_prefix('[').and_then(|rest| rest.split_once(']')) {
        Some((extras, rest)) => (extras.split(',').map(normal).collect(), rest),
        None => (Vec::new(), rest),
    };
    let version = rest.trim().trim_matches(['(', ')']).trim();
    let has_version = !version.is_empty() && !version.starts_with('@');
    Some(Required {
        name: normal(name),
        extras,
        version: has_version.then(|| version.to_owned()),
        line,
        path: path.to_owned(),
    })
}

/// True for the name of a group or a file of packages that only the
/// developers need (32d, D35).
pub(crate) fn is_development(name: &str) -> bool {
    name.to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| {
            matches!(
                word,
                "dev"
                    | "devel"
                    | "development"
                    | "test"
                    | "tests"
                    | "testing"
                    | "doc"
                    | "docs"
                    | "lint"
                    | "linting"
                    | "typing"
                    | "types"
                    | "ci"
                    | "build"
            )
        })
}

#[cfg(test)]
mod tests;
