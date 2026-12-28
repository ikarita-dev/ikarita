//! The statements at the top of a file, each with the names that it gives and the names that it uses: one function of a file does not use what another one uses (33g, "The addresses to check").

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::inner::{Inner, Start};
use crate::loads::Load;
use crate::parse::{JsFile, TYPE_KINDS, fixed_text, line_of, source_of, text};

/// The name of a whole module: `import * as db`, `export * from "./x"`.
pub(crate) const ALL: &str = "*";

/// What a statement declares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Shape {
    /// A function, or a class with one method.
    Function,
    /// A class with two methods or more: who uses one runs not each one.
    Class,
    #[default]
    Value,
}

/// One statement at the top of a file that is no import. The parse child sends
/// only the fields that are not empty: most statements have one or two.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Block {
    /// The names that it declares; `default` for `export default`. A
    /// statement with no name runs when the file loads.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(deserialize_with = "crate::exact::list")]
    pub names: Vec<String>,
    /// The names of the file that its code uses: `repairs`, or `db.find` for a
    /// name of a whole module.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(deserialize_with = "crate::exact::list")]
    pub uses: Vec<String>,
    /// The modules that it loads by a call, `import("./x")`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub loads: Vec<Load>,
    pub shape: Shape,
    /// The functions that its objects hold.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inner: Vec<Inner>,
    /// `users.find` for each name of the file with a member, `users` for one
    /// with none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(deserialize_with = "crate::exact::list")]
    pub members: Vec<String>,
    /// It gives an address to a library: `new OpenAI({ baseURL })`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub gives_base: bool,
    /// The names of the libraries that get only fixed addresses.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fixed_bases: Vec<String>,
    /// The names that it sets up as a client of something outside.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub clients: Vec<String>,
    /// The calls that can start a sign-in.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub starts: Vec<Start>,
    pub first: u32,
    pub last: u32,
}

/// `export { local as name }`, also `from` a module.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Export {
    pub name: String,
    pub local: String,
    pub module: Option<String>,
}

/// Fills the blocks and the exports of a file, after its imports.
pub(crate) fn blocks(top: &[Node<'_>], source: &str, file: &mut JsFile) {
    for node in top {
        let module = source_of(*node).and_then(|own| fixed_text(own, source));
        match node.kind() {
            // An import with no name only runs the module.
            "import_statement" => {
                let mut cursor = node.walk();
                let mut inner = node.named_children(&mut cursor);
                if let Some(module) = module
                    && !inner.any(|own| own.kind() == "import_clause")
                {
                    file.blocks.push(Block {
                        loads: vec![Load {
                            module,
                            names: Vec::new(),
                        }],
                        first: line_of(*node),
                        last: line_of(*node),
                        ..Block::default()
                    });
                }
            }
            "export_statement" if module.is_some() || clause(*node).is_some() => {
                let is_type = node.child(1).is_some_and(|own| own.kind() == "type");
                if !is_type {
                    exports(*node, module.as_deref(), source, file);
                }
            }
            _ if is_type(*node) => {}
            _ => file.blocks.push(Block {
                names: names(*node, source),
                shape: crate::inner::shape(*node),
                first: line_of(*node),
                last: u32::try_from(node.end_position().row).map_or(u32::MAX, |row| row + 1),
                ..Block::default()
            }),
        }
    }
    let whole: BTreeSet<String> = file
        .taken
        .iter()
        .filter(|own| own.name == ALL)
        .map(|own| own.local.clone())
        .collect();
    let mut known: BTreeSet<String> = file.taken.iter().map(|own| own.local.clone()).collect();
    known.extend(file.blocks.iter().flat_map(|own| own.names.iter().cloned()));
    let at: HashMap<u32, usize> = (0..)
        .zip(&file.blocks)
        .map(|(at, own)| (own.first, at))
        .collect();
    for node in top {
        let own = at.get(&line_of(*node)).copied();
        let Some(own) = own.filter(|_| node.kind() != "import_statement") else {
            continue;
        };
        let mut uses = BTreeSet::new();
        let mut members = BTreeSet::new();
        let mut loads = BTreeSet::new();
        let mut gives_base = false;
        let mut clients = BTreeSet::new();
        let mut bases: std::collections::BTreeMap<String, bool> = std::collections::BTreeMap::new();
        let mut starts = Vec::new();
        let mut has_key = false;
        walk_up(*node, &mut |node, kind, up| match kind {
            "identifier" | "shorthand_property_identifier" => {
                if let Some((own, member)) = used(node, up, source, &known, &whole) {
                    uses.insert(own);
                    members.insert(member);
                }
            }
            "property_identifier" => gives_base |= text(node, source) == "baseURL",
            "pair" | "method_definition" => has_key = true,
            "call_expression" | "new_expression" => {
                loads.extend(crate::loads::load(node, source));
                clients.extend(crate::clients::client(node, source).map(str::to_owned));
                starts.extend(crate::inner::start(node, source));
                if let Some((name, is_fixed)) = crate::inner::base(node, source) {
                    *bases.entry(name.to_owned()).or_insert(true) &= is_fixed;
                }
            }
            _ => {}
        });
        // Two statements can be on one line.
        let block = &mut file.blocks[own];
        uses.extend(block.uses.drain(..));
        loads.extend(block.loads.drain(..));
        block.clients.extend(clients);
        block.gives_base |= gives_base;
        let fixed = bases.into_iter().filter(|(_, is_fixed)| *is_fixed);
        block.fixed_bases.extend(fixed.map(|(name, _)| name));
        let names = &block.names;
        block.uses = uses
            .into_iter()
            .filter(|own| !names.contains(own))
            .collect();
        block.loads = loads.into_iter().collect();
        block.members.extend(members);
        block.starts.extend(starts);
        let lines = block.first..=block.last;
        let is_set_up = file.signs_in.iter().any(|own| lines.contains(&own.line));
        if has_key && (is_set_up || block.shape == Shape::Value) {
            let inside = |node: Node<'_>| {
                let mut uses = BTreeSet::new();
                let mut loads = BTreeSet::new();
                walk_up(node, &mut |node, kind, up| match kind {
                    "identifier" | "shorthand_property_identifier" => {
                        uses.extend(used(node, up, source, &known, &whole).map(|own| own.0));
                    }
                    "call_expression" => loads.extend(crate::loads::load(node, source)),
                    _ => {}
                });
                (uses.into_iter().collect(), loads.into_iter().collect())
            };
            let inner = crate::inner::inner(*node, source, is_set_up, &inside);
            block.inner.extend(inner);
        }
    }
}

/// The name of the file that a node uses, as in `uses` and as in `members` of
/// a `Block`. `up` is the node that holds it.
fn used(
    node: Node<'_>,
    up: Option<Node<'_>>,
    source: &str,
    known: &BTreeSet<String>,
    whole: &BTreeSet<String>,
) -> Option<(String, String)> {
    let name = Some(text(node, source)).filter(|own| known.contains(*own))?;
    let member = up.and_then(|up| member_of(up, node, source));
    let member = member.map_or_else(|| name.to_owned(), |own| format!("{name}.{own}"));
    let own = if whole.contains(name) { &member } else { name };
    Some((own.to_owned(), member))
}

/// `x` of `db.x` and of `<db.x />`.
pub(crate) fn member<'s>(node: Node<'_>, source: &'s str) -> Option<&'s str> {
    member_of(node.parent()?, node, source)
}

/// The same, with the node that holds it: a tree looks for `parent()` from its
/// root, which takes long in a file with many statements.
fn member_of<'s>(up: Node<'_>, node: Node<'_>, source: &'s str) -> Option<&'s str> {
    let is_object = up.child_by_field_name("object") == Some(node);
    let own = up.child_by_field_name("property").filter(|_| is_object)?;
    Some(text(own, source))
}

/// Each node of a statement that is no type.
pub(crate) fn walk<'t>(node: Node<'t>, act: &mut dyn FnMut(Node<'t>)) {
    walk_up(node, &mut |own, _, _| act(own));
}

/// The same, with the kind of each node and the node that holds it; none for
/// the first one.
fn walk_up<'t>(node: Node<'t>, act: &mut dyn FnMut(Node<'t>, &str, Option<Node<'t>>)) {
    let mut cursor = node.walk();
    let mut above: Vec<Node<'t>> = Vec::new();
    loop {
        let own = cursor.node();
        let kind = own.kind();
        let is_type = TYPE_KINDS.contains(&kind);
        if !is_type {
            act(own, kind, above.last().copied());
        }
        if !is_type && cursor.goto_first_child() {
            above.push(own);
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return;
            }
            above.pop();
        }
    }
}

/// A statement that is only for the compiler.
fn is_type(node: Node<'_>) -> bool {
    let own = node.child_by_field_name("declaration").unwrap_or(node);
    let kinds = [
        "comment",
        "interface_declaration",
        "type_alias_declaration",
        "function_signature",
        "ambient_declaration",
    ];
    kinds.contains(&own.kind())
}

fn clause(node: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = node.walk();
    let mut inner = node.named_children(&mut cursor);
    inner.find(|own| own.kind() == "export_clause")
}

fn exports(node: Node<'_>, module: Option<&str>, source: &str, file: &mut JsFile) {
    let mut push = |name: &str, local: &str| {
        file.exports.push(Export {
            name: name.to_owned(),
            local: local.to_owned(),
            module: module.map(str::to_owned),
        });
    };
    let Some(clause) = clause(node) else {
        let mut cursor = node.walk();
        let space = node
            .named_children(&mut cursor)
            .find(|own| own.kind() == "namespace_export");
        let name = space.and_then(|own| own.named_child(0));
        push(name.map_or(ALL, |own| text(own, source)), ALL);
        return;
    };
    let mut cursor = clause.walk();
    for own in clause.named_children(&mut cursor) {
        let is_type = own.child(0).is_some_and(|own| own.kind() == "type");
        let Some(local) = own.child_by_field_name("name").filter(|_| !is_type) else {
            continue;
        };
        let name = own.child_by_field_name("alias").unwrap_or(local);
        push(text(name, source), text(local, source));
    }
}

/// The names that a statement declares.
fn names(node: Node<'_>, source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut cursor = node.walk();
    let is_default = node.kind() == "export_statement"
        && node
            .children(&mut cursor)
            .any(|own| own.kind() == "default");
    if is_default {
        found.push("default".to_owned());
    }
    let declared = match node.kind() {
        "export_statement" => node
            .child_by_field_name("declaration")
            .or_else(|| node.child_by_field_name("value")),
        _ => Some(node),
    };
    if let Some(declared) = declared {
        crate::named::declared(declared, &mut |name| {
            found.push(text(name, source).to_owned())
        });
    }
    found
}
