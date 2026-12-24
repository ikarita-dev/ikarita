//! The folders of `//go:embed` in one file (28a, D715): each variable with its patterns, and where its value goes: to a file server, to a template engine, or to another name of the package.

use std::collections::HashSet;

use ikarita_model::repo_path::at_or_below;
use tree_sitter::Node;

use super::mount::Mount;
use super::path::NAMES;
use super::{GoFolders, Look};
use crate::patterns::{call_name, field_children, items, line, text, unparen};

/// One variable of `//go:embed`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Embed {
    pub name: String,
    /// The folder or the file of each pattern, from the folder of the file.
    pub paths: Vec<String>,
    pub line: u32,
}

/// A name of a package: a variable, or a function by its result.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub(crate) struct Key {
    /// The import path; `None` for the package of the file.
    pub package: Option<String>,
    pub name: String,
}

/// The folder below a value that a use takes: `fs.Sub(files, "dist")`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Under {
    Fixed(String),
    NotFixed,
}

impl Under {
    /// The folder `next` below this one.
    pub(crate) fn join(&self, next: &Under) -> Under {
        match (self, next) {
            (Under::Fixed(first), Under::Fixed(next)) => {
                Under::Fixed(format!("{first}/{next}").trim_matches('/').to_owned())
            }
            _ => Under::NotFixed,
        }
    }
}

/// The value of a name comes from another name.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Flow {
    pub to: String,
    pub from: Key,
    pub under: Under,
}

/// What a use does with a value.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum SinkUse {
    /// A template engine reads it.
    Template,
    /// The program serves it, at this place when the code says it.
    Serve(Option<Mount>),
}

/// A use of a value.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Sink {
    pub from: Key,
    pub under: Under,
    pub used: SinkUse,
}

/// The folder of a pattern: `all:web/*` gives `web`.
fn folder_of_pattern(pattern: &str) -> String {
    let pattern = pattern.trim_matches(['"', '`']);
    let pattern = pattern.strip_prefix("all:").unwrap_or(pattern);
    let fixed = pattern
        .split('/')
        .take_while(|piece| !piece.contains(['*', '?', '[']));
    let path = fixed.collect::<Vec<_>>().join("/");
    if path.is_empty() {
        ".".to_owned()
    } else {
        path
    }
}

impl<'t> Look<'t> {
    /// The variables of `//go:embed` of the file, and the names that get
    /// their values.
    pub(super) fn embeds(&self, found: &mut GoFolders) {
        for declaration in items(self.root) {
            match declaration.kind() {
                "var_declaration" => {
                    let above = declaration;
                    let mut specs = Vec::new();
                    for child in items(declaration) {
                        match child.kind() {
                            "var_spec" => specs.push((child, above)),
                            "var_spec_list" => {
                                specs.extend(items(child).into_iter().map(|spec| (spec, spec)));
                            }
                            _ => {}
                        }
                    }
                    for (spec, above) in specs {
                        self.variable(spec, above, found);
                    }
                }
                "function_declaration" | "method_declaration" => {
                    self.results(declaration, found);
                }
                _ => {}
            }
        }
    }

    fn variable(&self, spec: Node<'t>, above: Node<'t>, found: &mut GoFolders) {
        let names = field_children(spec, "name");
        let Some(name) = names.first().map(|name| text(*name, self.source)) else {
            return;
        };
        let mut paths = Vec::new();
        let mut at = line(spec);
        let mut before = above.prev_sibling();
        while let Some(comment) = before.filter(|node| node.kind() == "comment") {
            if let Some(patterns) = text(comment, self.source).strip_prefix("//go:embed ") {
                paths.extend(patterns.split_whitespace().map(folder_of_pattern));
                at = line(comment);
            }
            before = comment.prev_sibling();
        }
        if !paths.is_empty() {
            // `frontend frontend/unit`: the upper folder holds the lower one.
            paths.sort();
            paths.dedup();
            let all = paths.clone();
            paths.retain(|path| {
                !all.iter()
                    .any(|upper| upper != path && upper != "." && at_or_below(upper, path))
            });
            found.embeds.push(Embed {
                name: name.to_owned(),
                paths,
                line: at,
            });
        }
        let value = spec.child_by_field_name("value").map(items);
        if let Some(value) = value.and_then(|values| values.first().copied()) {
            self.flow(name, value, found);
        }
    }

    /// The values that a function returns first.
    fn results(&self, function: Node<'t>, found: &mut GoFolders) {
        if !self.holds_files() {
            return;
        }
        let Some(name) = function.child_by_field_name("name") else {
            return;
        };
        for node in crate::patterns::nodes(function) {
            if node.kind() == "return_statement"
                && self.function(node).is_some_and(|f| f.id() == function.id())
                && let Some(value) = items(node).first()
            {
                let value = if value.kind() == "expression_list" {
                    items(*value).first().copied()
                } else {
                    Some(*value)
                };
                if let Some(value) = value {
                    self.flow(text(name, self.source), value, found);
                }
            }
        }
    }

    /// True for a file that can hold or pass embedded files.
    fn holds_files(&self) -> bool {
        let mut paths = self.imports.values();
        paths.any(|path| matches!(*path, "embed" | "io/fs"))
    }

    fn flow(&self, to: &str, value: Node<'t>, found: &mut GoFolders) {
        if !self.holds_files() {
            return;
        }
        for (from, under) in self.origins(value, &mut HashSet::new()) {
            if from.package.is_some() || from.name != to {
                found.flows.push(Flow {
                    to: to.to_owned(),
                    from,
                    under,
                });
            }
        }
    }

    /// A use of a value by a file server.
    pub(super) fn sink(&self, call: Node<'t>, value: Node<'t>, found: &mut GoFolders) {
        let mount = self.mounted(call);
        for (from, under) in self.origins(value, &mut HashSet::new()) {
            found.sinks.push(Sink {
                from,
                under,
                used: SinkUse::Serve(mount.clone()),
            });
        }
    }

    /// A use of a value by a template engine.
    pub(super) fn template(&self, value: Node<'t>, found: &mut GoFolders) {
        for (from, under) in self.origins(value, &mut HashSet::new()) {
            found.sinks.push(Sink {
                from,
                under,
                used: SinkUse::Template,
            });
        }
    }

    /// The names of the package, or of another package, that give the
    /// value, with the folder below each one.
    fn origins(&self, node: Node<'t>, names: &mut HashSet<&'t str>) -> Vec<(Key, Under)> {
        let node = unparen(node);
        let whole = || Under::Fixed(String::new());
        match node.kind() {
            "identifier" => {
                let name = text(node, self.source);
                if let Some((scope, value)) = self.binding(node, name)
                    && scope != self.root.id()
                {
                    if names.len() >= NAMES || !names.insert(name) {
                        return Vec::new();
                    }
                    return self.origins(value, names);
                }
                let key = Key {
                    package: None,
                    name: name.to_owned(),
                };
                vec![(key, whole())]
            }
            "selector_expression" => {
                let operand = node.child_by_field_name("operand");
                let package = operand.and_then(|o| self.imports.get(text(o, self.source)));
                let name = node.child_by_field_name("field");
                match (package, name) {
                    (Some(package), Some(name)) => {
                        let key = Key {
                            package: Some((*package).to_owned()),
                            name: text(name, self.source).to_owned(),
                        };
                        vec![(key, whole())]
                    }
                    _ => Vec::new(),
                }
            }
            "call_expression" => self.origins_of_call(node, names),
            _ => Vec::new(),
        }
    }

    fn origins_of_call(&self, call: Node<'t>, names: &mut HashSet<&'t str>) -> Vec<(Key, Under)> {
        let Some((package, name)) = self.named(call) else {
            return Vec::new();
        };
        let arguments = call.child_by_field_name("arguments").map(items);
        let arguments = arguments.unwrap_or_default();
        let below = |first: Node<'t>, folder: Node<'t>, names: &mut HashSet<&'t str>| {
            let next = self.fixed(folder).map_or(Under::NotFixed, Under::Fixed);
            let origins = self.origins(first, names).into_iter();
            origins
                .map(|(key, under)| (key, under.join(&next)))
                .collect()
        };
        match (package, name, arguments.as_slice()) {
            ("io/fs", "Sub", [first, folder])
            | (_, "MustSubFS" | "EmbedFolder", [first, folder]) => below(*first, *folder, names),
            ("net/http", "FS", [first]) => self.origins(*first, names),
            // A function by its result, and the values that it gets.
            _ => {
                let key = Key {
                    package: (!package.is_empty()).then(|| package.to_owned()),
                    name: name.to_owned(),
                };
                let method = package.is_empty()
                    && call_name(call, self.source).is_some_and(|(operand, _)| operand.is_some());
                let mut found = vec![(key, Under::Fixed(String::new()))];
                if method {
                    // `files.ReadFile("a")` gives a file, no folder.
                    found.clear();
                }
                for argument in arguments {
                    let origins = self.origins(argument, names).into_iter();
                    found.extend(origins.map(|(key, _)| (key, Under::NotFixed)));
                }
                found
            }
        }
    }
}
