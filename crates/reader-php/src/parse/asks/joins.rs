//! The tables that a call joins to a query, as a text or as another query, also when the code builds the list in a variable of the same function (35a).

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{Ask, Asks};
use crate::parse::inside::property;
use crate::parse::{fixed_text, line_of, text};

/// A joined table: its fixed text, or no text and the value that stands for
/// it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Join {
    /// The query; none when the code does not say what the object is.
    pub of: Option<u32>,
    pub table: String,
    pub value: Option<u32>,
    pub line: u32,
    /// Only a query has such a call, so the object is one.
    pub sure: bool,
}

/// The calls whose first argument names tables, or is another query.
const JOINS: [&str; 20] = [
    "crossjoin",
    "crossjoinsub",
    "from",
    "fromsub",
    "innerjoin",
    "join",
    "joinlateral",
    "joinsub",
    "joinwhere",
    "leftjoin",
    "leftjoinlateral",
    "leftjoinsub",
    "leftjoinwhere",
    "rightjoin",
    "rightjoinsub",
    "rightjoinwhere",
    "straightjoin",
    "straightjoinsub",
    "union",
    "unionall",
];
/// The most joined tables of one call, the most levels of its value, and
/// the most texts and lists that the reader keeps for one variable.
const TABLES: usize = 32;
const LEVELS: usize = 8;
const PARTS: usize = 32;

/// One value that the code gives to a variable, by its place in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Part {
    start: usize,
    end: usize,
    /// `$join['Members'] = …`: one item of a list, with its key.
    key: Option<(usize, usize)>,
    pub(super) item: bool,
}

/// The query of a call, and if only a query has such a call.
#[derive(Clone, Copy)]
struct Of {
    of: Option<u32>,
    sure: bool,
}

/// What a value stands for in a join.
#[derive(Clone, Copy)]
enum Is {
    /// The text of a table, a query, or a list of them.
    Joined,
    /// The table of one join: a text or a query.
    Table,
}

impl<'t> Asks<'_, '_, 't> {
    /// Keeps the value of a variable, of `$join[] = …` and of `$join += …`.
    pub(super) fn keep_part(&mut self, left: Node<'_>, right: Node<'_>) {
        let (name, item) = match left.kind() {
            "variable_name" => (Some(left), false),
            "subscript_expression" => (left.named_child(0), true),
            _ => return,
        };
        let Some(name) = name.filter(|name| name.kind() == "variable_name") else {
            return;
        };
        let key = left.named_child(1).filter(|_| item);
        let part = Part {
            start: right.start_byte(),
            end: right.end_byte(),
            key: key.map(|key| (key.start_byte(), key.end_byte())),
            item,
        };
        let name = property(text(name, self.seen.source));
        let parts = self.inside.room.parts.entry(name).or_default();
        if parts.len() < PARTS {
            parts.push(part);
        }
    }

    /// The values of a variable: all of them, since the code can take each
    /// way.
    pub(super) fn parts(&self, name: Node<'_>) -> Vec<Part> {
        let name = property(text(name, self.seen.source));
        let parts = self.inside.room.parts.get(&name);
        parts.cloned().unwrap_or_default()
    }

    pub(super) fn node_at(&self, start: usize, end: usize) -> Option<Node<'t>> {
        let root = self.seen.above.first()?;
        root.named_descendant_for_byte_range(start, end)
    }

    pub(super) fn value_of(&self, part: Part) -> Option<Node<'t>> {
        self.node_at(part.start, part.end)
    }

    pub(super) fn key_of(&self, part: Part) -> Option<Node<'t>> {
        part.key.and_then(|(start, end)| self.node_at(start, end))
    }

    /// The tables that a call joins to the query `of`.
    pub(super) fn joins(&mut self, method: &str, call: Node<'_>, of: Option<u32>) {
        if JOINS.binary_search(&method).is_err() {
            return;
        }
        let Some(list) = call.child_by_field_name("arguments") else {
            return;
        };
        let mut left = TABLES;
        if let Some(value) = list.named_child(0).and_then(last) {
            // A list of rows has `join(', ')`, and an e-mail has `from`.
            let sure = match method {
                "from" => text(value, self.seen.source).contains(" as "),
                "join" => list.named_child_count() > 2,
                "fromsub" | "union" | "unionall" => false,
                _ => true,
            };
            self.joined(value, Is::Joined, Of { of, sure }, (0, &mut left));
        }
    }

    /// `find('all', ['join' => […]])`: `of` is the query that it gives.
    pub(super) fn joins_of_options(&mut self, call: Node<'_>, of: u32) {
        let Some(list) = call.child_by_field_name("arguments") else {
            return;
        };
        let of = Of {
            of: Some(of),
            sure: false,
        };
        let source = self.seen.source;
        let mut left = TABLES;
        let mut cursor = list.walk();
        for argument in list.named_children(&mut cursor) {
            let Some(value) = last(argument) else {
                continue;
            };
            let name = argument.child_by_field_name("name");
            if name.is_some_and(|name| text(name, source) == "join") {
                self.joined(value, Is::Joined, of, (0, &mut left));
            }
            if value.kind() == "array_creation_expression"
                && let Some(value) = item(value, "join", source)
            {
                self.joined(value, Is::Joined, of, (0, &mut left));
            }
        }
    }

    fn joined(&mut self, node: Node<'_>, is: Is, of: Of, (level, left): (usize, &mut usize)) {
        if level > LEVELS || *left == 0 {
            return;
        }
        let source = self.seen.source;
        let inner = level + 1;
        let field = |name: &str| node.child_by_field_name(name);
        match (node.kind(), is) {
            ("string" | "encapsed_string", _) => {
                let table = fixed_text(node, source).and_then(|word| table(&word));
                self.join(of, table.unwrap_or_default(), None, node, left);
            }
            ("parenthesized_expression", _) => {
                if let Some(value) = node.named_child(0) {
                    self.joined(value, is, of, (inner, left));
                }
            }
            ("conditional_expression", _) => {
                for value in [field("body"), field("alternative")].into_iter().flatten() {
                    self.joined(value, is, of, (inner, left));
                }
            }
            ("binary_expression", _)
                if field("operator")
                    .is_some_and(|sign| matches!(text(sign, source), "+" | "??")) =>
            {
                for value in [field("left"), field("right")].into_iter().flatten() {
                    self.joined(value, is, of, (inner, left));
                }
            }
            ("array_creation_expression", Is::Joined) => {
                // `['table' => 'members', 'alias' => …]` is one join.
                if let Some(value) = item(node, "table", source) {
                    self.joined(value, Is::Table, Of { sure: true, ..of }, (inner, left));
                    return;
                }
                let mut cursor = node.walk();
                for item in node.named_children(&mut cursor) {
                    if let Some(value) = last(item) {
                        self.joined(value, Is::Joined, of, (inner, left));
                    }
                }
            }
            ("function_call_expression", Is::Joined) if self.is_list(node) => {
                let Some(list) = field("arguments") else {
                    return;
                };
                let mut cursor = list.walk();
                for value in list.named_children(&mut cursor).filter_map(last) {
                    self.joined(value, is, of, (inner, left));
                }
            }
            ("variable_name", _) => self.variable(node, is, of, (level, left)),
            _ => {
                let value = self.value(node, inner);
                self.join(of, String::new(), value, node, left);
            }
        }
    }

    fn variable(&mut self, node: Node<'_>, is: Is, of: Of, (level, left): (usize, &mut usize)) {
        let name = property(text(node, self.seen.source));
        // `$join = array_merge($join, …)` names itself: it is empty then.
        let known = self.inside.room.parts.get_mut(&name);
        let known = known.map(std::mem::take);
        if known.as_ref().is_some_and(Vec::is_empty) {
            return;
        }
        let parts = known.unwrap_or_default();
        let is_list = parts.iter().any(|part| {
            let value = self.value_of(*part);
            part.item || value.is_some_and(|value| self.is_list(value))
        });
        if !is_list {
            // A query in a variable is known by its value.
            let value = self.value(node, level + 1);
            self.join(of, String::new(), value, node, left);
        }
        for part in parts.iter().filter(|_| is_list) {
            let Some(value) = self.value_of(*part) else {
                continue;
            };
            let key = self.key_of(*part);
            let key = key.and_then(|key| fixed_text(key, self.seen.source));
            match key.as_deref() {
                Some("alias" | "conditions" | "type") => {}
                Some("table") => self.joined(value, Is::Table, of, (level + 1, left)),
                _ => self.joined(value, is, of, (level + 1, left)),
            }
        }
        if !parts.is_empty() {
            self.inside.room.parts.insert(name, parts);
        }
    }

    /// A text, a list, or two lists in one.
    fn is_list(&self, node: Node<'_>) -> bool {
        let function = node.child_by_field_name("function");
        match node.kind() {
            "array_creation_expression" | "string" | "encapsed_string" => true,
            _ => function.is_some_and(|name| text(name, self.seen.source).ends_with("array_merge")),
        }
    }

    fn join(
        &mut self,
        of: Of,
        table: String,
        value: Option<u32>,
        node: Node<'_>,
        left: &mut usize,
    ) {
        *left -= 1;
        self.push(Ask::Join(Join {
            of: of.of,
            table,
            value,
            line: line_of(node),
            sure: of.sure,
        }));
    }
}

/// The value of an argument, or of an item of a list.
fn last(node: Node<'_>) -> Option<Node<'_>> {
    let count = u32::try_from(node.named_child_count()).unwrap_or(0);
    node.named_child(count.checked_sub(1)?)
}

/// The value with this key in a list.
fn item<'t>(list: Node<'t>, name: &str, source: &str) -> Option<Node<'t>> {
    let mut cursor = list.walk();
    let mut items = list.named_children(&mut cursor);
    items.find_map(|item| {
        let value = item.named_child(1)?;
        let key = fixed_text(item.named_child(0)?, source)?;
        (key == name).then_some(value)
    })
}

/// `members` of `members as m`; none for the text of a query.
fn table(word: &str) -> Option<String> {
    let name = word.trim().split([' ', '\n', '\t']).next()?;
    let name = name.replace(['`', '"'], "");
    let is_name =
        |letter: char| letter.is_alphanumeric() || matches!(letter, '_' | '.' | '-' | '$');
    (!name.is_empty() && name.len() <= 100 && name.chars().all(is_name)).then_some(name)
}
