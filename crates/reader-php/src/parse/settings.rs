use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{fixed_text, line_of, text};

/// The most settings of one file that count.
const SETTINGS: usize = 2_000;
/// The deepest array that counts: `Datasources`, `default`, `driver`.
const DEPTH: usize = 4;

/// The value of one setting of a configuration file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Setting {
    Text(String),
    /// `env('DB_CONNECTION', 'sqlite')`: the name and the default.
    Env(String, Option<String>),
    /// `Mysql::class`, as the code writes the name.
    Class(String),
}

/// One setting of an array that a file returns: its keys from the top, its
/// value and its line (31c, D573).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Keyed {
    pub keys: Vec<String>,
    pub value: Setting,
    pub line: u32,
}

/// The settings of `return [ … ];` at the top of a file.
pub(super) fn settings(root: Node<'_>, source: &str) -> Vec<Keyed> {
    let array = returned(root);
    let mut found = Vec::new();
    if let Some(array) = array {
        collect(array, source, &mut Vec::new(), &mut found);
    }
    found
}

/// The first keys of that array, with any value.
pub(super) fn words(root: Node<'_>, source: &str) -> Vec<String> {
    let Some(array) = returned(root) else {
        return Vec::new();
    };
    let mut cursor = array.walk();
    array
        .named_children(&mut cursor)
        .filter(|item| item.named_child_count() > 1)
        .filter_map(|item| fixed_text(item.named_child(0)?, source))
        .take(SETTINGS)
        .collect()
}

fn returned(root: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = root.walk();
    root.named_children(&mut cursor)
        .filter(|node| node.kind() == "return_statement")
        .find_map(|node| node.named_child(0))
        .filter(|node| node.kind() == "array_creation_expression")
}

/// The recursion ends at `DEPTH` arrays.
fn collect(array: Node<'_>, source: &str, keys: &mut Vec<String>, found: &mut Vec<Keyed>) {
    let mut cursor = array.walk();
    for item in array.named_children(&mut cursor) {
        if found.len() >= SETTINGS {
            return;
        }
        let (Some(key), Some(value)) = (item.named_child(0), item.named_child(1)) else {
            continue;
        };
        let Some(key) = fixed_text(key, source) else {
            continue;
        };
        keys.push(key);
        if value.kind() == "array_creation_expression" {
            if keys.len() < DEPTH {
                collect(value, source, keys, found);
            }
        } else if let Some(setting) = setting(value, source) {
            found.push(Keyed {
                keys: keys.clone(),
                value: setting,
                line: line_of(item),
            });
        }
        keys.pop();
    }
}

fn setting(node: Node<'_>, source: &str) -> Option<Setting> {
    match node.kind() {
        "string" | "encapsed_string" => fixed_text(node, source).map(Setting::Text),
        "class_constant_access_expression" => {
            let class = text(node.named_child(0)?, source);
            Some(Setting::Class(class.to_owned()))
        }
        "function_call_expression" => {
            let function = text(node.child_by_field_name("function")?, source);
            if function.trim_start_matches('\\') != "env" {
                return None;
            }
            let arguments = node.child_by_field_name("arguments")?;
            let argument = |at: u32| arguments.named_child(at)?.named_child(0);
            let name = fixed_text(argument(0)?, source)?;
            // The default can be a class: `env('DRIVER', Mysql::class)`.
            let default = argument(1).and_then(|value| match setting(value, source)? {
                Setting::Text(text) | Setting::Class(text) => Some(text),
                Setting::Env(_, default) => default,
            });
            Some(Setting::Env(name, default))
        }
        _ => None,
    }
}
