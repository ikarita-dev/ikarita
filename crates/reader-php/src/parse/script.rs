use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Tree};

use super::errors::errors;
use super::eval::{Eval, ROOM, members};
use super::names::{Names, imported};
use super::text;
use super::value::Value;

/// The calls of a file of routes, commands or providers (31e): what each
/// statement at its top gives, and the same for the methods of its classes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Script {
    pub body: Vec<Value>,
    pub methods: Vec<(String, Vec<Value>)>,
    /// The first and the last line of each branch and of each loop: this code
    /// does not always run.
    pub branches: Vec<(u32, u32)>,
    /// True when the tree has an error, or a value is too deep.
    pub partial: bool,
}

/// The calls of a tree. Only the statements at the top and the bodies of
/// methods and closures count: nothing runs.
pub(super) fn script(tree: &Tree, source: &str) -> Script {
    let (partial, limit) = errors(tree, source);
    let mut script = Script {
        partial,
        ..Script::default()
    };
    let known = members(tree.root_node(), source);
    let mut names = Names::default();
    let mut spaces = vec![tree.root_node()];
    while let Some(space) = spaces.pop() {
        let mut cursor = space.walk();
        for node in space.named_children(&mut cursor) {
            match node.kind() {
                "namespace_definition" => {
                    let name = node.child_by_field_name("name");
                    names.enter(name.map_or("", |name| text(name, source)));
                    spaces.extend(node.child_by_field_name("body"));
                }
                "namespace_use_declaration" => {
                    for import in imported(node, source) {
                        names.import(import.function, &import.name, import.alias);
                    }
                }
                "class_declaration" => {
                    let mut eval = Eval::new(source, &names, &known);
                    eval.limit = limit;
                    methods(node, &mut eval, &mut script);
                    script.partial |= eval.over;
                    script.branches.append(&mut eval.branches);
                }
                _ => {}
            }
        }
        let mut eval = Eval::new(source, &names, &known);
        eval.limit = limit;
        eval.steps(space, ROOM, &mut script.body);
        script.partial |= eval.over;
        script.branches.append(&mut eval.branches);
    }
    script
}

fn methods(class: Node<'_>, eval: &mut Eval<'_, '_>, script: &mut Script) {
    let Some(body) = class.child_by_field_name("body") else {
        return;
    };
    let mut cursor = body.walk();
    for method in body.named_children(&mut cursor) {
        let (Some(name), Some(code)) = (
            method.child_by_field_name("name"),
            method.child_by_field_name("body"),
        ) else {
            continue;
        };
        let mut steps = Vec::new();
        eval.steps(code, ROOM, &mut steps);
        script
            .methods
            .push((text(name, eval.source).to_owned(), steps));
    }
}
