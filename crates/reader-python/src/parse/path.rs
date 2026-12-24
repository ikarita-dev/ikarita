use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::names::Names;
use super::{arguments, bare, children, fixed_text, text};

/// A path that the code builds from fixed texts (32b, "How a path is read").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FilePath {
    /// True for a path from the folder of the file; false for one from the
    /// App folder.
    pub from_file: bool,
    /// The path from there; it can have `..`, and is empty for the folder.
    pub path: String,
}

/// The paths of the names of a file, for example `BASE_DIR`.
pub(super) type Paths = HashMap<String, FilePath>;

/// The most expressions inside one path.
const DEPTH: usize = 24;

impl FilePath {
    fn join(mut self, name: &str) -> Self {
        if !name.is_empty() {
            if !self.path.is_empty() {
                self.path.push('/');
            }
            self.path.push_str(name);
        }
        self
    }
}

/// `__file__` itself: its parent is the folder of the file.
const THIS_FILE: &str = "\0file";

/// The path of an expression; `None` when a piece of it is not fixed.
pub(super) fn path(node: Node<'_>, source: &str, names: &Names, paths: &Paths) -> Option<FilePath> {
    let found = piece(node, source, names, paths, DEPTH)?;
    (found.path != THIS_FILE).then_some(found)
}

fn parent(path: FilePath) -> FilePath {
    if path.path == THIS_FILE {
        FilePath {
            path: String::new(),
            ..path
        }
    } else {
        path.join("..")
    }
}

fn piece(
    node: Node<'_>,
    source: &str,
    names: &Names,
    paths: &Paths,
    depth: usize,
) -> Option<FilePath> {
    let depth = depth.checked_sub(1)?;
    let node = bare(node);
    let again = |node| piece(node, source, names, paths, depth);
    if let Some(fixed) = fixed_text(node, source) {
        let absolute = fixed.starts_with('/') || fixed.contains("://");
        return (!absolute).then_some(FilePath {
            from_file: false,
            path: fixed,
        });
    }
    match node.kind() {
        "identifier" => match text(node, source) {
            "__file__" => Some(FilePath {
                from_file: true,
                path: THIS_FILE.to_owned(),
            }),
            name => paths.get(name).cloned(),
        },
        "attribute" if text(node.child_by_field_name("attribute")?, source) == "parent" => {
            again(node.child_by_field_name("object")?).map(parent)
        }
        // `Path(__file__).parents[1]`
        "subscript" => {
            let value = node.child_by_field_name("value")?;
            if value.kind() != "attribute"
                || text(value.child_by_field_name("attribute")?, source) != "parents"
            {
                return None;
            }
            let up: usize = text(node.child_by_field_name("subscript")?, source)
                .parse()
                .ok()?;
            let mut found = again(value.child_by_field_name("object")?)?;
            for _ in 0..=up.min(DEPTH) {
                found = parent(found);
            }
            Some(found)
        }
        "binary_operator" => {
            let sign = text(node.child_by_field_name("operator")?, source);
            let right = fixed_text(node.child_by_field_name("right")?, source)?;
            let left = again(node.child_by_field_name("left")?)?;
            match sign {
                "/" => Some(left.join(&right)),
                "+" => right.strip_prefix('/').map(|right| left.join(right)),
                _ => None,
            }
        }
        "call" => {
            let function = node.child_by_field_name("function")?;
            let given = arguments(node, source);
            let full = names.full(function, source).unwrap_or_default();
            let last = full.rsplit('.').next().unwrap_or_default();
            let of_path = full.starts_with("os.path.") || full.starts_with("pathlib.");
            if of_path || last == full {
                match last {
                    "dirname" => return again(*given.plain.first()?).map(parent),
                    "abspath" | "realpath" | "normpath" | "str" | "Path" | "PurePath"
                        if given.plain.len() == 1 =>
                    {
                        return again(given.plain[0]);
                    }
                    "join" | "Path" => {
                        return joined(again(*given.plain.first()?)?, &given.plain[1..], source);
                    }
                    _ => {}
                }
            }
            if matches!(full.as_str(), "os.getcwd" | "pathlib.Path.cwd") {
                return Some(FilePath {
                    from_file: false,
                    path: String::new(),
                });
            }
            // A method of a path: `.resolve()`, `.joinpath("static")`.
            if function.kind() != "attribute" {
                return None;
            }
            let on = again(function.child_by_field_name("object")?)?;
            match text(function.child_by_field_name("attribute")?, source) {
                "resolve" | "absolute" | "as_posix" | "expanduser" => Some(on),
                "joinpath" => joined(on, &given.plain, source),
                _ => None,
            }
        }
        _ => None,
    }
}

fn joined(mut path: FilePath, rest: &[Node<'_>], source: &str) -> Option<FilePath> {
    for node in rest {
        path = path.join(&fixed_text(*node, source)?);
    }
    Some(path)
}

/// The paths of a list such as `STATICFILES_DIRS`; an item can also be a
/// pair of a prefix and a path.
pub(super) fn list(node: Node<'_>, source: &str, names: &Names, paths: &Paths) -> Vec<FilePath> {
    let node = bare(node);
    if !matches!(node.kind(), "list" | "tuple" | "set") {
        return Vec::new();
    }
    children(node)
        .into_iter()
        .filter_map(|item| {
            let item = bare(item);
            if item.kind() == "tuple" {
                return path(*children(item).last()?, source, names, paths);
            }
            path(item, source, names, paths)
        })
        .collect()
}
