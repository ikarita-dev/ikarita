//! The names that get a value: an assignment, a `:=` and the names of a `for`.

use tree_sitter::Node;

use super::body::Maker;
use super::{Bind, Ex};
use crate::parse::{children, node_kind, text};

impl Maker<'_> {
    pub(super) fn assignment(&mut self, node: Node<'_>) {
        let field = |name: &str| node.child_by_field_name(name);
        let of = field("type").map(|own| self.run(own));
        let Some(right) = field("right") else {
            if let Some(left) = field("left").filter(|left| node_kind(*left) == "identifier") {
                self.bind(text(left, self.source), Bind::Value(None, of));
            }
            return;
        };
        // `a = b = value`.
        if node_kind(right) == "assignment" {
            self.assignment(right);
        }
        let value = if node_kind(right) == "assignment" {
            let mut inner = right;
            while node_kind(inner) == "assignment" {
                match inner.child_by_field_name("right") {
                    Some(own) => inner = own,
                    None => return,
                }
            }
            self.ex(inner, 0)
        } else {
            let value = self.run(right);
            self.runs(value.clone());
            value
        };
        if let Some(left) = field("left") {
            self.set(left, value, of);
        }
    }

    fn set(&mut self, left: Node<'_>, value: Ex, of: Option<Ex>) {
        match node_kind(left) {
            "identifier" => {
                let name = text(left, self.source);
                if name == "__tablename__"
                    && let Some(class) = self.class
                {
                    self.found.classes[class].is_table = true;
                }
                self.bind(name, Bind::Value(Some(value), of));
            }
            "attribute" => {
                let on = left.child_by_field_name("object");
                let name = left.child_by_field_name("attribute");
                let class = self.found.functions[self.at].class;
                if let (Some(on), Some(name), Some(class)) = (on, name, class)
                    && text(on, self.source) == "self"
                {
                    let own = (
                        text(name, self.source).to_owned(),
                        self.at,
                        Bind::Value(Some(value), of),
                    );
                    self.found.classes[class].sets.push(own);
                }
            }
            "pattern_list" | "tuple_pattern" => {
                let names = children(left);
                match value {
                    Ex::List(all) if all.len() == names.len() => {
                        for (left, value) in names.into_iter().zip(all) {
                            self.set(left, value, None);
                        }
                    }
                    _ => {
                        for left in names {
                            self.set(left, Ex::Hole, None);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// `x := value` inside an expression.
    pub(super) fn named(&mut self, node: Node<'_>, depth: usize) -> Ex {
        let Some(value) = node.child_by_field_name("value") else {
            return Ex::Hole;
        };
        let value = self.ex(value, depth);
        if let Some(name) = node.child_by_field_name("name") {
            self.bind(
                text(name, self.source),
                Bind::Value(Some(value.clone()), None),
            );
        }
        value
    }

    /// The names of `for x in value`, also in a comprehension.
    pub(super) fn each(&mut self, node: Node<'_>) {
        let (Some(left), Some(right)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("right"),
        ) else {
            return;
        };
        let value = self.ex(right, 0);
        if node_kind(left) == "identifier" {
            self.bind(text(left, self.source), Bind::Each(value));
            return;
        }
        // `for name, kind in (("a", 1), ("b", 2))`.
        for (at, own) in children(left).into_iter().enumerate() {
            if node_kind(own) == "identifier" {
                let column = match &value {
                    Ex::List(rows) => rows
                        .iter()
                        .map(|row| match row {
                            Ex::List(row) => row.get(at).cloned().unwrap_or_default(),
                            _ => Ex::Hole,
                        })
                        .collect(),
                    _ => vec![Ex::Hole],
                };
                self.bind(text(own, self.source), Bind::Each(Ex::List(column)));
            }
        }
    }
}
