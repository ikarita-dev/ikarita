//! The calls of one file that read files (28a, "How a reader finds a content folder"; D505): the path of each call, as far as it is a fixed text.
//!
//! A path goes through `path.join`, templates, `+` and the bindings of
//! the same file, at most 4 names, as an address does (22a).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::address::Collector;
use crate::parse::{JsFile, fixed_text, is_meta, line_of, text};

mod names;
mod path;

use names::{member, names};
use path::Fixed;

/// Where a path starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Start {
    /// The App folder: `process.cwd()`, or a plain string.
    App,
    /// The folder of the file: `__dirname`, `import.meta.dirname`.
    File,
}

/// One path that a call reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FoundRead {
    pub start: Start,
    /// The fixed path from the start, or its fixed start.
    pub path: String,
    /// True when the code adds names to the fixed start.
    pub open: bool,
    pub line: u32,
}

/// The calls of `fs` whose first argument is a path (28a).
const READS: [&str; 8] = [
    "readFile",
    "readFileSync",
    "readdir",
    "readdirSync",
    "opendir",
    "createReadStream",
    "stat",
    "existsSync",
];

/// The modules whose names count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Module {
    Fs,
    Path,
    Loaders,
}

fn module_of(name: &str) -> Option<Module> {
    match name.strip_prefix("node:").unwrap_or(name) {
        "fs" | "fs/promises" => Some(Module::Fs),
        "path" | "path/posix" => Some(Module::Path),
        "astro/loaders" => Some(Module::Loaders),
        _ => None,
    }
}

/// The names of the file that come from these modules: the module, and its
/// member; `None` for the module itself.
type Names<'t> = HashMap<&'t str, (Module, Option<&'t str>)>;

struct Reader<'c, 't> {
    collector: &'c Collector<'t>,
    source: &'t str,
    names: Names<'t>,
}

/// Adds the reads of a file with no syntax error. `top` holds the
/// statements at its top.
pub(crate) fn reads<'t>(
    top: &[Node<'t>],
    source: &'t str,
    collector: &Collector<'t>,
    file: &mut JsFile,
) {
    // Most files import none of these modules and have no glob.
    let some = file.loads.is_some()
        || file
            .imports
            .iter()
            .any(|import| module_of(&import.name).is_some());
    if !some {
        return;
    }
    let reader = Reader {
        collector,
        source,
        names: names(top, source, collector),
    };
    for call in &collector.calls {
        if call.kind() == "call_expression" {
            reader.call(*call, file);
        }
    }
}

/// The path up to its first name with a sign of a glob.
fn before_glob(path: &str) -> String {
    let pieces: Vec<&str> = path
        .split('/')
        .take_while(|piece| !piece.contains(['*', '?', '[', '{', '(']))
        .collect();
    pieces.join("/")
}

impl<'t> Reader<'_, 't> {
    /// The function of one of the modules that a call runs.
    fn function(&self, node: Node<'t>) -> Option<(Module, &'t str)> {
        match node.kind() {
            "identifier" => {
                let (module, member) = self.names.get(text(node, self.source))?;
                Some((*module, (*member)?))
            }
            "member_expression" => {
                let name = text(node.child_by_field_name("property")?, self.source);
                Some((self.module(node.child_by_field_name("object")?)?, name))
            }
            _ => None,
        }
    }

    /// The module that a node is: `fs`, `fs.promises`, `path.posix`.
    fn module(&self, node: Node<'t>) -> Option<Module> {
        match node.kind() {
            "identifier" => match self.names.get(text(node, self.source))? {
                (module, None) => Some(*module),
                _ => None,
            },
            "member_expression" => {
                let property = text(node.child_by_field_name("property")?, self.source);
                if member(property).is_some() {
                    return None;
                }
                self.module(node.child_by_field_name("object")?)
            }
            _ => None,
        }
    }

    fn call(&self, node: Node<'t>, file: &mut JsFile) {
        let (Some(function), Some(arguments)) = (
            node.child_by_field_name("function"),
            node.child_by_field_name("arguments"),
        ) else {
            return;
        };
        let Some(first) = arguments.named_child(0) else {
            return;
        };
        let line = line_of(node);
        if function.kind() == "member_expression" && is_meta(function, self.source, "glob") {
            self.meta_glob(first, line, file);
            return;
        }
        let path = match self.function(function) {
            Some((Module::Fs, name)) if READS.contains(&name) => self.path(first),
            Some((Module::Loaders, "glob")) => {
                let Some(base) = self.base_of(first) else {
                    return;
                };
                self.path(base).map(|path| Fixed {
                    path: before_glob(&path.path),
                    ..path
                })
            }
            _ => return,
        };
        match path {
            Some(path) if path.absolute => {}
            Some(path) => file.reads.push(FoundRead {
                start: path.start,
                path: path.path,
                open: path.open,
                line,
            }),
            None => {
                file.read_dynamic.get_or_insert(line);
            }
        }
    }

    /// The value of the key `base` of the options of `glob` of Astro.
    fn base_of(&self, options: Node<'t>) -> Option<Node<'t>> {
        let mut cursor = options.walk();
        options.named_children(&mut cursor).find_map(|item| {
            if item.kind() == "shorthand_property_identifier" {
                return (text(item, self.source) == "base").then_some(item);
            }
            let key = text(item.child_by_field_name("key")?, self.source);
            (key.trim_matches(['"', '\'']) == "base")
                .then(|| item.child_by_field_name("value"))
                .flatten()
        })
    }

    /// `import.meta.glob("/src/notes/*.md")`: from the App folder with `/`,
    /// from the folder of the file with `./` and `../`. An alias of the
    /// bundler and an exclusion (`!…`) give nothing.
    fn meta_glob(&self, argument: Node<'t>, line: u32, file: &mut JsFile) {
        let mut cursor = argument.walk();
        let globs: Vec<Node<'t>> = if argument.kind() == "array" {
            argument.named_children(&mut cursor).collect()
        } else {
            vec![argument]
        };
        for glob in globs {
            let Some(glob) = fixed_text(glob, self.source) else {
                file.read_dynamic.get_or_insert(line);
                continue;
            };
            let (start, path) = match glob.strip_prefix('/') {
                Some(rest) => (Start::App, rest),
                None if glob.starts_with('.') => (Start::File, glob.as_str()),
                None => continue,
            };
            file.reads.push(FoundRead {
                start,
                path: before_glob(path),
                open: false,
                line,
            });
        }
    }
}

#[cfg(test)]
mod tests;
