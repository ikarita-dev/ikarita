use std::collections::HashMap;

use tree_sitter::Node;

use super::expr::Eval;
use super::names::Names;
use super::setup::texts;
use super::web::functions;
use super::{Bind, PyFile, bare, children, classes, doc, fixed_text, text};

/// The imports of a statement, by its first byte: the place of each one in
/// the list of the file, and the local names that it gives.
pub(super) type Statements = HashMap<usize, Vec<(usize, Vec<(String, String)>)>>;

/// The rank of a definition of a name: a class or a function, then an
/// import, then a value (`except ImportError: json = None`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Value,
    Import,
    Definition,
}

struct Top<'s> {
    source: &'s str,
    ranks: HashMap<String, Rank>,
}

impl Top<'_> {
    fn bind(&mut self, file: &mut PyFile, name: &str, rank: Rank, bind: Bind) {
        if self.ranks.get(name).is_none_or(|before| *before <= rank) {
            self.ranks.insert(name.to_owned(), rank);
            file.binds.insert(name.to_owned(), bind);
        }
    }

    /// The names that the left side of an assignment binds.
    fn targets(&mut self, file: &mut PyFile, node: Node<'_>) {
        let mut todo = vec![node];
        while let Some(node) = todo.pop() {
            match node.kind() {
                "identifier" => {
                    let name = text(node, self.source);
                    self.bind(file, name, Rank::Value, Bind::Own);
                }
                "pattern_list" | "tuple_pattern" | "list_pattern" | "list_splat_pattern"
                | "as_pattern_target" => todo.extend(children(node)),
                _ => {}
            }
        }
    }
}

fn is_dunder(name: &str) -> bool {
    name.starts_with("__") && name.ends_with("__")
}

/// The statements of the top level, also inside `if`, `try`, `with` and
/// `for`: the names, the star imports, `__all__`, the classes, and if the
/// file is quiet (32b, 32c).
pub(super) fn top(
    root: Node<'_>,
    source: &str,
    names: &Names,
    statements: &Statements,
    limit: usize,
    left: &mut usize,
    file: &mut PyFile,
) {
    file.doc = doc::docstring(root, source).and_then(|node| doc::doc(node, source));
    file.quiet = true;
    let docstring = doc::docstring(root, source).map(|node| node.start_byte());
    let mut eval = Eval {
        source,
        names,
        left,
    };
    file.web.functions = functions(root, &mut eval);
    let mut top = Top {
        source,
        ranks: HashMap::new(),
    };
    // The size of the code, without the docstring and the imports.
    let size = |node: Node<'_>| node.byte_range().len();
    let code: usize = children(root)
        .into_iter()
        .filter(|node| {
            !node.kind().starts_with("import") && node.kind() != "future_import_statement"
        })
        .map(size)
        .sum::<usize>()
        .saturating_sub(doc::docstring(root, source).map_or(0, size));
    let mut todo: Vec<Node<'_>> = children(root);
    todo.reverse();
    while let Some(node) = todo.pop() {
        if node.start_byte() >= limit || node.is_error() {
            continue;
        }
        let mut quiet = false;
        match node.kind() {
            "future_import_statement" | "pass_statement" => quiet = true,
            "import_statement" | "import_from_statement" => {
                quiet = true;
                for (at, locals) in statements.get(&node.start_byte()).into_iter().flatten() {
                    if file.imports[*at].named == super::Named::Star {
                        file.stars.push(*at);
                    }
                    for (local, name) in locals {
                        top.bind(file, local, Rank::Import, Bind::Import(*at, name.clone()));
                    }
                }
            }
            "class_definition" => {
                if let Some(mut class) = classes::class(node, source, names, &mut eval) {
                    class.main = size(node) * 2 >= code;
                    top.bind(file, &class.name, Rank::Definition, Bind::Own);
                    file.classes.push(class);
                }
            }
            "function_definition" => {
                if let Some(name) = node.child_by_field_name("name") {
                    top.bind(file, text(name, source), Rank::Definition, Bind::Own);
                }
            }
            "decorated_definition" => {
                todo.extend(node.child_by_field_name("definition"));
                quiet = true;
            }
            "type_alias_statement" => {
                if let Some(left) = node.child_by_field_name("left") {
                    let name = text(left, source).split('[').next().unwrap_or("").trim();
                    top.bind(file, name, Rank::Value, Bind::Own);
                }
            }
            "expression_statement" => {
                let inner = children(node);
                quiet = inner
                    .first()
                    .is_some_and(|value| Some(value.start_byte()) == docstring);
                for inner in inner {
                    if !matches!(inner.kind(), "assignment" | "augmented_assignment") {
                        continue;
                    }
                    let Some(left) = inner.child_by_field_name("left") else {
                        continue;
                    };
                    top.targets(file, left);
                    let name = text(left, source);
                    quiet = is_dunder(name);
                    if name == "__all__"
                        && let Some(value) = inner.child_by_field_name("right").map(bare)
                    {
                        let all = matches!(value.kind(), "list" | "tuple")
                            && children(value)
                                .iter()
                                .all(|item| fixed_text(*item, source).is_some());
                        file.all = (all && inner.kind() == "assignment").then(|| {
                            texts(value, source)
                                .into_iter()
                                .map(|(name, _)| name)
                                .collect()
                        });
                    }
                }
            }
            // The statements inside a block; its own names go with them.
            "if_statement"
            | "elif_clause"
            | "else_clause"
            | "try_statement"
            | "except_clause"
            | "except_group_clause"
            | "finally_clause"
            | "with_statement"
            | "for_statement"
            | "while_statement"
            | "block" => {
                quiet = matches!(
                    node.kind(),
                    "if_statement" | "else_clause" | "try_statement" | "except_clause" | "block"
                );
                if node.kind() == "for_statement"
                    && let Some(left) = node.child_by_field_name("left")
                {
                    top.targets(file, left);
                }
                let condition = node.child_by_field_name("condition").map(|c| c.id());
                let inner: Vec<Node<'_>> = children(node)
                    .into_iter()
                    .filter(|child| Some(child.id()) != condition)
                    .filter(|child| {
                        child.kind() == "block"
                            || child.kind().ends_with("_clause")
                            || child.kind().ends_with("_statement")
                            || child.kind().ends_with("_definition")
                    })
                    .collect();
                todo.extend(inner.into_iter().rev());
            }
            _ => {}
        }
        file.quiet &= quiet;
    }
}
