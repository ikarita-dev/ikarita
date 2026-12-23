//! The names of a file that come from the modules `fs`, `path` and `astro/loaders`, by `import`, `require` and `import()` (28a).

use tree_sitter::Node;

use super::{Module, Names, module_of};
use crate::address::Collector;
use crate::parse::{fixed_text, source_of, text};

/// The names of the `import` statements and of the `require` and
/// `import()` calls of the file.
pub(super) fn names<'t>(top: &[Node<'t>], source: &'t str, collector: &Collector<'t>) -> Names<'t> {
    let mut names = Names::new();
    for node in top.iter().filter(|node| node.kind() == "import_statement") {
        let module = source_of(*node)
            .and_then(|source_node| fixed_text(source_node, source))
            .and_then(|name| module_of(&name));
        if let Some(module) = module {
            let mut cursor = node.walk();
            for clause in node.named_children(&mut cursor) {
                if clause.kind() == "import_clause" {
                    clause_names(clause, source, module, &mut names);
                }
            }
        }
    }
    for call in &collector.calls {
        let function = call.child_by_field_name("function");
        let loads = function.is_some_and(|function| {
            function.kind() == "import" || text(function, source) == "require"
        });
        if !loads {
            continue;
        }
        let module = call
            .child_by_field_name("arguments")
            .and_then(|arguments| arguments.named_child(0))
            .and_then(|argument| fixed_text(argument, source))
            .and_then(|name| module_of(&name));
        if let Some(module) = module {
            binding_names(*call, source, module, &mut names);
        }
    }
    names
}

/// The member of a name: `promises` of `fs` has the same functions, and a
/// default import is the module.
pub(super) fn member(name: &str) -> Option<&str> {
    (!matches!(name, "promises" | "default" | "posix")).then_some(name)
}

/// `fs`, `* as fs` and `{ readFile as read }` of an import.
fn clause_names<'t>(clause: Node<'t>, source: &'t str, module: Module, names: &mut Names<'t>) {
    let mut cursor = clause.walk();
    for item in clause.named_children(&mut cursor) {
        match item.kind() {
            "identifier" => {
                names.insert(text(item, source), (module, None));
            }
            "namespace_import" => {
                if let Some(name) = item.named_child(0) {
                    names.insert(text(name, source), (module, None));
                }
            }
            "named_imports" => {
                let mut cursor = item.walk();
                for one in item.named_children(&mut cursor) {
                    let Some(name) = one.child_by_field_name("name") else {
                        continue;
                    };
                    let local = one.child_by_field_name("alias").unwrap_or(name);
                    names.insert(text(local, source), (module, member(text(name, source))));
                }
            }
            _ => {}
        }
    }
}

/// The names of the variable that holds `require("fs")`,
/// `require("fs").promises` or `await import("fs")`.
fn binding_names<'t>(call: Node<'t>, source: &'t str, module: Module, names: &mut Names<'t>) {
    let mut value = call;
    let declarator = loop {
        let Some(parent) = value.parent() else {
            return;
        };
        match parent.kind() {
            "await_expression" | "parenthesized_expression" => value = parent,
            "member_expression"
                if parent
                    .child_by_field_name("property")
                    .is_some_and(|name| member(text(name, source)).is_none()) =>
            {
                value = parent;
            }
            "variable_declarator" => break parent,
            _ => return,
        }
    };
    let Some(pattern) = declarator.child_by_field_name("name") else {
        return;
    };
    if pattern.kind() == "identifier" {
        names.insert(text(pattern, source), (module, None));
        return;
    }
    let mut cursor = pattern.walk();
    for item in pattern.named_children(&mut cursor) {
        let (name, local) = match item.kind() {
            "shorthand_property_identifier_pattern" => (Some(item), Some(item)),
            "pair_pattern" => (
                item.child_by_field_name("key"),
                item.child_by_field_name("value"),
            ),
            _ => continue,
        };
        if let (Some(name), Some(local)) = (name, local) {
            names.insert(text(local, source), (module, member(text(name, source))));
        }
    }
}
