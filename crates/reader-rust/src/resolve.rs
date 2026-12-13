//! The file of a `mod x;` item (04b, "The module tree"): the module
//! folder of a file, the inline modules around the item, `#[path]`, and
//! `x.rs` before `x/mod.rs`. A folder is a path relative to the root of
//! the tree; the root itself is the empty text.

use std::collections::BTreeSet;

/// A Rust file of the module walk, with its folders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileContext {
    /// The path of the file F.
    pub path: String,
    /// The folder D of F.
    pub folder: String,
    /// The module folder M of F.
    pub module_folder: String,
}

impl FileContext {
    /// A root file of a target: M = D.
    pub(crate) fn root(path: &str) -> Self {
        let folder = parent(path);
        FileContext {
            path: path.to_owned(),
            module_folder: folder.clone(),
            folder,
        }
    }

    /// The file of a module: M = D for a file `mod.rs` or a file that a
    /// `#[path]` attribute gave, else D/<file name without `.rs`>.
    pub(crate) fn module(path: &str, from_path_attribute: bool) -> Self {
        let folder = parent(path);
        let name = path.rsplit('/').next().unwrap_or(path);
        let module_folder = if from_path_attribute || name == "mod.rs" {
            folder.clone()
        } else {
            join(&folder, name.strip_suffix(".rs").unwrap_or(name))
        };
        FileContext {
            path: path.to_owned(),
            folder,
            module_folder,
        }
    }
}

/// The file of the item `mod <name>;` in the file of `context`, inside
/// the inline modules whose folder names are `inline` (each the value of
/// its `#[path]`, or its name), with the value of its own `#[path]`.
/// `None` when no file of the tree is found.
pub(crate) fn module_file(
    context: &FileContext,
    inline: &[String],
    name: &str,
    path: Option<&str>,
    files: &BTreeSet<String>,
) -> Option<String> {
    let inner = inline
        .iter()
        .fold(context.module_folder.clone(), |folder, name| {
            join(&folder, name)
        });
    let in_tree = |candidate: Option<String>| candidate.filter(|path| files.contains(path));
    match path {
        Some(value) if inline.is_empty() => in_tree(normal(&context.folder, value)),
        Some(value) => in_tree(normal(&inner, value)),
        None => in_tree(normal(&inner, &format!("{name}.rs")))
            .or_else(|| in_tree(normal(&inner, &format!("{name}/mod.rs")))),
    }
}

/// The folder of a path: the empty text for a file in the root.
pub(crate) fn parent(path: &str) -> String {
    path.rsplit_once('/')
        .map_or_else(String::new, |(folder, _)| folder.to_owned())
}

/// The folder joined with a name, with no `.` or `..` removed.
fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// The path of `relative` in `folder`, without `.` and `..` names, or
/// `None` when it leaves the root of the tree or is absolute.
fn normal(folder: &str, relative: &str) -> Option<String> {
    if relative.starts_with('/') {
        return None;
    }
    let mut names: Vec<&str> = folder.split('/').filter(|name| !name.is_empty()).collect();
    for name in relative.split('/') {
        match name {
            "" | "." => {}
            ".." => {
                names.pop()?;
            }
            other => names.push(other),
        }
    }
    Some(names.join("/"))
}

#[cfg(test)]
mod tests;
