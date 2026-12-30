//! The names that get a value: an assignment, a `:=` and the names of a `for`.

use tree_sitter::Node;

use super::body::Maker;
use super::{Bind, Ex};
use crate::parse::{children, line_of, node_kind, text};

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
        // `abstract = False` in a class says nothing: it is the same as no line.
        if self.class.is_some()
            && node_kind(right) == "false"
            && let Some(left) = field("left")
            && ["abstract", "proxy"].contains(&text(left, self.source))
        {
            return;
        }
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
            self.keep_given(left, right);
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
                self.field(left);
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
                    // `name, run = STEPS[kind]`: an item of the value.
                    value => {
                        for (at, left) in names.into_iter().enumerate() {
                            self.set(left, item(&value, at), None);
                        }
                    }
                }
            }
            // `kwargs["shop"] = shop`: the function gives a value with this name.
            "subscript" if text(left, self.source).starts_with("kwargs[") => {
                let name = left.child_by_field_name("subscript");
                if let Some(name) = name.filter(|own| node_kind(*own) == "string") {
                    let name = self.ex(name, 0);
                    self.bind("", Bind::Value(Some(name), None));
                }
            }
            _ => {}
        }
    }

    /// `user.name = value`: a new value for a field.
    pub(super) fn field(&mut self, left: Node<'_>) {
        let field = |name: &str| left.child_by_field_name(name);
        if let (Some(on), Some(name)) = (field("object"), field("attribute")) {
            let on = self.ex(on, 0);
            if on != Ex::Hole {
                let own = (on, text(name, self.source).to_owned(), line_of(left));
                self.found.functions[self.at].sets.push(own);
            }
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
        let (value, counts) = rows(&value);
        if counts {
            // `for at, row in enumerate(ROWS)`.
            if let [at, own] = children(left).as_slice() {
                self.row(*at, &Ex::Hole);
                self.row(*own, &row(value));
            }
        } else if node_kind(left) == "identifier" {
            let bind = Bind::Each(value.clone());
            self.bind(text(left, self.source), bind);
        } else {
            self.row(left, &row(value));
        }
    }

    /// The names of one row: `name, run` or `at, (name, run)`.
    fn row(&mut self, left: Node<'_>, value: &Ex) {
        if node_kind(left) == "identifier" {
            let bind = Bind::Value(Some(value.clone()), None);
            self.bind(text(left, self.source), bind);
            return;
        }
        for (at, own) in children(left).into_iter().enumerate() {
            self.row(own, &item(value, at));
        }
    }
}

/// The list that a `for` goes through, and true when each row has a number or
/// a key before it.
fn rows(value: &Ex) -> (&Ex, bool) {
    let Ex::Call(call) = value else {
        return (value, false);
    };
    match (&call.callee, call.args.first()) {
        (Ex::Name(name), Some(own)) => match name.as_str() {
            "enumerate" => (own, true),
            "list" | "reversed" | "set" | "sorted" | "tuple" => (own, false),
            _ => (value, false),
        },
        (Ex::Field(on, name), None) if name == "items" => (on, true),
        (Ex::Field(on, name), None) if name == "values" => (on, false),
        _ => (value, false),
    }
}

/// Any row of a list. No code writes it so.
fn row(list: &Ex) -> Ex {
    Ex::Index(Box::new(list.clone()), vec![Ex::Name("row".to_owned())])
}

/// The item of a value at a place: `value[at]`, with one hole more than the
/// place. No code writes it.
fn item(value: &Ex, at: usize) -> Ex {
    match value {
        Ex::Hole => Ex::Hole,
        value => Ex::Index(Box::new(value.clone()), vec![Ex::Hole; at + 1]),
    }
}
