use std::collections::HashMap;

use tree_sitter::Node;

use super::nodes::kind;
use super::{Import, Named, text};

/// What each local name of a file stands for: the dotted name of the module
/// or of the item that an import gives it. A relative import keeps its
/// dots: `from ..core import db` makes `db` the name `..core.db`.
#[derive(Default)]
pub(super) struct Names(HashMap<String, String>);

impl Names {
    pub(super) fn add(&mut self, local: &str, full: String) {
        self.0.entry(local.to_owned()).or_insert(full);
    }

    /// The full name of `a.b.c`; `None` for each other expression.
    pub(super) fn full(&self, node: Node<'_>, source: &str) -> Option<String> {
        let mut node = node;
        let mut tail: Vec<&str> = Vec::new();
        while kind(node) == "attribute" {
            tail.push(text(node.child_by_field_name("attribute")?, source));
            node = node.child_by_field_name("object")?;
        }
        if kind(node) != "identifier" {
            return None;
        }
        let head = text(node, source);
        let mut full = self.0.get(head).map_or(head, String::as_str).to_owned();
        for name in tail.iter().rev() {
            full.push('.');
            full.push_str(name);
        }
        Some(full)
    }
}

/// The dotted name of an import, with the dots of a relative one.
fn full_module(import: &Import) -> String {
    let dots = ".".repeat(usize::try_from(import.level).unwrap_or(0));
    format!("{dots}{}", import.module)
}

/// The imports of one statement, each with the local names that it gives:
/// `(import, [(local name, name in the module)])`.
pub(super) fn imports(
    node: Node<'_>,
    source: &str,
    names: &mut Names,
) -> Vec<(Import, Vec<(String, String)>)> {
    let line = super::line_of(node);
    let mut cursor = node.walk();
    let items: Vec<Node<'_>> = node.children_by_field_name("name", &mut cursor).collect();
    // `a.b as c` has its name and its alias; a plain name has no alias.
    let parts = |item: Node<'_>| -> (String, Option<String>) {
        if item.kind() == "aliased_import" {
            let name = item.child_by_field_name("name");
            let alias = item.child_by_field_name("alias");
            (
                name.map_or("", |name| text(name, source)).to_owned(),
                alias.map(|alias| text(alias, source).to_owned()),
            )
        } else {
            (text(item, source).to_owned(), None)
        }
    };
    if node.kind() == "import_statement" {
        return items
            .into_iter()
            .map(|item| {
                let (module, alias) = parts(item);
                let module: String = module.split_whitespace().collect();
                let mut locals = Vec::new();
                match alias {
                    Some(alias) => {
                        names.add(&alias, module.clone());
                        locals.push((alias, String::new()));
                    }
                    None => {
                        let first = module.split('.').next().unwrap_or(&module);
                        names.add(first, first.to_owned());
                    }
                }
                let import = Import {
                    module,
                    level: 0,
                    named: Named::Module,
                    line,
                };
                (import, locals)
            })
            .collect();
    }
    let Some(module) = node.child_by_field_name("module_name") else {
        return Vec::new();
    };
    let written: String = text(module, source).split_whitespace().collect();
    let module = written.trim_start_matches('.');
    let mut import = Import {
        module: module.to_owned(),
        level: u32::try_from(written.len() - module.len()).unwrap_or(u32::MAX),
        named: Named::Star,
        line,
    };
    let mut locals = Vec::new();
    if !items.is_empty() {
        let base = full_module(&import);
        let mut taken = Vec::new();
        for item in items {
            let (name, alias) = parts(item);
            let local = alias.unwrap_or_else(|| name.clone());
            let between = if base.is_empty() || base.ends_with('.') {
                ""
            } else {
                "."
            };
            names.add(&local, format!("{base}{between}{name}"));
            locals.push((local, name.clone()));
            taken.push(name);
        }
        import.named = Named::Names(taken);
    }
    vec![(import, locals)]
}

/// The names that one import statement gives, each with its full name.
pub(crate) fn imported(node: Node<'_>, source: &str) -> Vec<(String, String)> {
    let mut names = Names::default();
    imports(node, source, &mut names);
    let mut found: Vec<(String, String)> = names.0.into_iter().collect();
    found.sort();
    found
}
