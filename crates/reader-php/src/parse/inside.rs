//! What each method of a file names, so that the map can follow one route to the code, the tables and the pages that its method uses (33b, "The pages to check").

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::members::Seen;
use super::value::HOLE;
use super::{REFERENCES, fixed_text, line_of, text};

/// What a site names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub(crate) enum Kind {
    /// The full name of a class.
    Class,
    /// A function: the first of the names that PHP tries.
    Function,
    /// `$this->name` or `self::name`, in lowercase.
    Member,
    /// The layout of CakePHP; no text for no layout.
    Layout,
    /// The same inside a condition.
    MaybeLayout,
}

/// One method, or the code of the file that is in no method.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Member {
    /// The name in lowercase: PHP finds a method in each case. No text for
    /// the code in no method.
    pub name: String,
    pub first: u32,
    pub last: u32,
    pub names: Vec<(Kind, String)>,
}

/// The members of a file, the code in no method first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Inside {
    pub members: Vec<Member>,
    /// The properties that hold an object of a class: `$this->orders` with
    /// the class of its type or of its value, the property in lowercase.
    pub holds: Vec<(String, String)>,
    #[serde(skip)]
    seen: HashSet<(usize, Kind, String)>,
    /// The parameters of the constructor with their class.
    #[serde(skip)]
    given: Vec<(String, String)>,
}

impl Inside {
    /// The member with the code of a line.
    pub(crate) fn at(&self, line: u32) -> Option<&Member> {
        let mut methods = self.members.iter().skip(1);
        methods
            .find(|member| (member.first..=member.last).contains(&line))
            .or(self.members.first())
    }

    fn add(&mut self, member: usize, kind: Kind, name: String) {
        if self.seen.len() < REFERENCES && self.seen.insert((member, kind, name.clone())) {
            self.members[member].names.push((kind, name));
        }
    }
}

/// The kinds of a node around a call that make it run only sometimes.
const CONDITIONS: [&str; 7] = [
    "if_statement",
    "switch_statement",
    "conditional_expression",
    "match_expression",
    "catch_clause",
    "anonymous_function",
    "arrow_function",
];

fn property(name: &str) -> String {
    name.trim_start_matches('$').to_ascii_lowercase()
}

/// Takes the names of one node; `seen` has the nodes above it.
pub(super) fn take(kind: &str, node: Node<'_>, seen: &Seen<'_, '_>, inside: &mut Inside) {
    if inside.members.is_empty() {
        inside.members.push(Member::default());
    }
    let source = seen.source;
    let field = |name: &str| node.child_by_field_name(name);
    if kind == "method_declaration" && seen.in_class() {
        let name = field("name").map_or("", |name| text(name, source));
        let last = u32::try_from(node.end_position().row).map_or(u32::MAX, |row| row + 1);
        inside.members.push(Member {
            name: name.to_ascii_lowercase(),
            first: line_of(node),
            last,
            names: Vec::new(),
        });
        return;
    }
    let mut above = seen.above.iter();
    let in_method = above.any(|node| node.kind() == "method_declaration");
    let member = if in_method {
        inside.members.len() - 1
    } else {
        0
    };
    match kind {
        "name" | "qualified_name" | "relative_name" => {
            if let Some(class) = class(node, seen) {
                inside.add(member, Kind::Class, class);
            }
        }
        "member_access_expression"
        | "nullsafe_member_access_expression"
        | "member_call_expression"
        | "nullsafe_member_call_expression" => {
            let name = field("name").map_or("", |name| text(name, source));
            if field("object").is_some_and(|object| text(object, source) == "$this") {
                inside.add(member, Kind::Member, name.to_ascii_lowercase());
            }
            layout_call(node, name, seen, member, inside);
        }
        "scoped_call_expression" | "scoped_property_access_expression" => {
            let own = field("scope").map_or("", |scope| text(scope, source));
            if let (true, Some(name)) = (matches!(own, "self" | "static" | "parent"), field("name"))
            {
                inside.add(member, Kind::Member, property(text(name, source)));
            }
        }
        "function_call_expression" => {
            if let Some(function) = field("function").filter(|node| node.kind().ends_with("name"))
                && let Some(name) = seen.names.function(text(function, source)).first()
            {
                inside.add(member, Kind::Function, name.clone());
            }
        }
        "property_declaration" => {
            let Some(class) = field("type").and_then(|node| type_of(node, seen)) else {
                return;
            };
            let mut cursor = node.walk();
            for item in node.named_children(&mut cursor) {
                if item.kind() == "property_element"
                    && let Some(name) = item.named_child(0)
                {
                    let name = property(text(name, source));
                    inside.holds.push((name, class.clone()));
                }
            }
        }
        "property_promotion_parameter" | "simple_parameter" => {
            let Some(class) = field("type").and_then(|node| type_of(node, seen)) else {
                return;
            };
            let name = property(field("name").map_or("", |name| text(name, source)));
            if kind == "property_promotion_parameter" {
                inside.holds.push((name, class));
            } else if inside.members[member].name == "__construct" {
                inside.given.push((name, class));
            }
        }
        "assignment_expression" => assigned(node, seen, member, inside),
        _ => {}
    }
}

/// The class that a name node names by its place: the grammar gives the same
/// node for a class, a function, a method and a constant.
fn class(node: Node<'_>, seen: &Seen<'_, '_>) -> Option<String> {
    let parent = seen.above.last()?;
    let first = node.start_byte() == parent.start_byte();
    let names = match parent.kind() {
        "use_declaration" | "named_type" | "attribute" | "object_creation_expression" => true,
        "scoped_call_expression"
        | "scoped_property_access_expression"
        | "class_constant_access_expression" => first,
        "binary_expression" => {
            !first
                && parent
                    .child_by_field_name("operator")
                    .is_some_and(|sign| text(sign, seen.source).eq_ignore_ascii_case("instanceof"))
        }
        _ => false,
    };
    let written = text(node, seen.source);
    let own = ["self", "static", "parent"];
    (names && !own.iter().any(|word| written.eq_ignore_ascii_case(word)))
        .then(|| seen.names.class(written))
}

/// The class of a type with one class: `Orders` or `?Orders`.
fn type_of(node: Node<'_>, seen: &Seen<'_, '_>) -> Option<String> {
    let named = match node.kind() {
        "named_type" => node,
        "optional_type" => node.named_child(0)?,
        _ => return None,
    };
    Some(seen.names.class(text(named, seen.source)))
}

/// `$this->orders = $orders` of the constructor, `$this->orders = new …`, and
/// the layout of the first versions of CakePHP.
fn assigned(node: Node<'_>, seen: &Seen<'_, '_>, member: usize, inside: &mut Inside) {
    let (Some(left), Some(right)) = (
        node.child_by_field_name("left"),
        node.child_by_field_name("right"),
    ) else {
        return;
    };
    let source = seen.source;
    let own = left
        .child_by_field_name("object")
        .is_some_and(|object| text(object, source) == "$this");
    let (true, Some(name)) = (own, left.child_by_field_name("name")) else {
        return;
    };
    let name = property(text(name, source));
    if name == "layout" {
        layout(Some(right), seen, member, inside);
        return;
    }
    let class = match right.kind() {
        "variable_name" if inside.members[member].name == "__construct" => {
            let given = property(text(right, source));
            let mut all = inside.given.iter();
            all.find(|(name, _)| *name == given)
                .map(|(_, class)| class.clone())
        }
        "object_creation_expression" => right
            .named_child(0)
            .filter(|class| class.kind().ends_with("name"))
            .map(|class| seen.names.class(text(class, source))),
        _ => None,
    };
    inside.holds.extend(class.map(|class| (name, class)));
}

/// The calls of CakePHP that choose the layout.
fn layout_call(
    node: Node<'_>,
    name: &str,
    seen: &Seen<'_, '_>,
    member: usize,
    inside: &mut Inside,
) {
    let argument = |at: u32| {
        node.child_by_field_name("arguments")
            .and_then(|list| list.named_child(at)?.named_child(0))
    };
    match name {
        "setLayout" | "layout" => {
            if let Some(value) = argument(0) {
                layout(Some(value), seen, member, inside);
            }
        }
        "disableAutoLayout" => layout(None, seen, member, inside),
        "enableAutoLayout" | "autoLayout"
            if argument(0)
                .is_some_and(|value| text(value, seen.source).eq_ignore_ascii_case("false")) =>
        {
            layout(None, seen, member, inside);
        }
        "render" => {
            if let Some(value) = argument(1) {
                layout(Some(value), seen, member, inside);
            }
        }
        _ => {}
    }
}

fn layout(value: Option<Node<'_>>, seen: &Seen<'_, '_>, member: usize, inside: &mut Inside) {
    let name = match value {
        None => String::new(),
        Some(value) if matches!(value.kind(), "null" | "boolean") => String::new(),
        Some(value) => fixed_text(value, seen.source).unwrap_or_else(|| HOLE.to_string()),
    };
    let mut around = seen.above.iter().rev();
    let sometimes = around
        .by_ref()
        .take_while(|node| node.kind() != "method_declaration")
        .any(|node| CONDITIONS.contains(&node.kind()));
    let kind = if sometimes {
        Kind::MaybeLayout
    } else {
        Kind::Layout
    };
    inside.add(member, kind, name);
}

#[cfg(test)]
mod tests {
    use super::Kind;
    use crate::parse::PhpParser;

    #[test]
    fn each_method_has_its_own_names() {
        let code = "<?php\nnamespace App;\nuse App\\Orders;\nuse App\\Old;\nclass A {\n private ?Orders $orders;\n use Pays;\n function __construct(private Mail $mail, Old $old) {\n  $this->old = $old;\n }\n function Show() {\n  $this->orders->all(); self::check(); new Old(); help();\n  if ($x) { $this->viewBuilder()->setLayout('print'); }\n }\n function raw() { $this->viewBuilder()->disableAutoLayout(); }\n}\n";
        let file = PhpParser::new().expect("a parser").code(code);
        let inside = &file.inside;
        let has = |name: &str, kind: Kind, value: &str| {
            let member = inside.members.iter().find(|m| m.name == name);
            member.is_some_and(|m| m.names.contains(&(kind, value.to_owned())))
        };
        assert!(has("", Kind::Class, "App\\Pays"));
        assert!(!has("", Kind::Class, "App\\Old"));
        assert!(has("show", Kind::Class, "App\\Old"));
        assert!(has("show", Kind::Member, "orders") && has("show", Kind::Member, "check"));
        assert!(has("show", Kind::Function, "app\\help"));
        assert!(has("show", Kind::MaybeLayout, "print"));
        assert!(has("raw", Kind::Layout, ""));
        let holds: Vec<String> = inside
            .holds
            .iter()
            .map(|(name, class)| format!("{name} {class}"))
            .collect();
        assert_eq!(
            holds,
            ["orders App\\Orders", "mail App\\Mail", "old App\\Old"]
        );
        assert_eq!(inside.at(12).map(|m| m.name.as_str()), Some("show"));
        assert_eq!(inside.at(6).map(|m| m.name.as_str()), Some(""));
    }
}
