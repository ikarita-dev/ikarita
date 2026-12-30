//! The lines that run only for some requests: `if self.action == "list"`, and
//! `if created` in a function that hears a signal (D1159).

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::Ex;
use super::body::Maker;
use crate::parse::{children, line_of, node_kind, text};

/// Lines that run only when the answer to a question is `is`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Guard {
    #[serde(rename = "a")]
    pub asks: Asks,
    #[serde(rename = "i")]
    pub is: bool,
    /// The line of the `if`, then the first and the last line that it guards.
    #[serde(rename = "l")]
    pub lines: (u32, u32, u32),
}

/// What an `if` asks about a request or about a row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Asks {
    /// Is the action of the view one of these?
    #[serde(rename = "a")]
    Action(Vec<String>),
    /// Is the method of the request one of these?
    #[serde(rename = "v")]
    Method(Vec<String>),
    /// `created`, `not self.pk`: is the row a new one?
    #[serde(rename = "n")]
    New,
    /// `form_type == FeedingForm`: the caller knows it, and the map does not.
    #[serde(rename = "c")]
    Class,
    /// A value that only some callers give, with its name. The map does not know which one, so
    /// it leaves out the lines with it and the ones without it.
    #[serde(rename = "o")]
    Given(String),
    /// `sender in WATCHED`, `isinstance(instance, Check)`.
    #[serde(rename = "s")]
    Sender(Ex),
    /// `hasattr(instance, "to_dict")`.
    #[serde(rename = "h")]
    Has(String),
    /// A parameter that is `True` or `False` when the code says nothing else.
    #[serde(rename = "f")]
    Flag(String),
    /// `self.instance.pk` in a form: does the table have its row? True for
    /// `self.instance` alone.
    #[serde(rename = "w")]
    Held(bool),
    /// `if shop is not None`: a parameter that is `None` when a call does not
    /// give it.
    #[serde(rename = "p")]
    Said(String),
    /// `if shop is None: shop = example()`: the lines that use a parameter
    /// which gets this value when a call does not give it.
    #[serde(rename = "d")]
    Filled(String, Ex),
    /// `action == "post_add"` in a function that hears a saved row too: the
    /// lines are for the rows that a relation joins.
    #[serde(rename = "j")]
    Join,
    /// Another question about the model of the row.
    #[serde(rename = "m")]
    Model,
}

impl Guard {
    pub(crate) fn is_action(&self) -> bool {
        matches!(self.asks, Asks::Action(_))
    }

    pub(crate) fn is_method(&self) -> bool {
        matches!(self.asks, Asks::Method(_))
    }

    pub(crate) fn has(&self, line: u32) -> bool {
        self.lines.1 <= line && line <= self.lines.2
    }
}

/// The action of a view of the REST framework.
const ACTION: [&str; 3] = [
    "self.action",
    "getattr(self, \"action\", None)",
    "getattr(self, \"action\", \"\")",
];

/// The method of a request.
const METHOD: [&str; 2] = ["request.method", "self.request.method"];

/// `FeedingForm`, but not `ACTIVE` and not `None`.
fn is_class(name: &str) -> bool {
    name.starts_with(char::is_uppercase)
        && name.contains(char::is_lowercase)
        && name.chars().all(char::is_alphanumeric)
        && !["None", "True", "False"].contains(&name)
}

/// A condition: its question, and the answer that it needs.
pub(super) type Test = (Asks, bool);

fn last_line(node: Node<'_>) -> u32 {
    u32::try_from(node.end_position().row + 1).unwrap_or(u32::MAX)
}

/// The conditions of `a and (b)`.
pub(super) fn both(node: Node<'_>) -> Vec<Node<'_>> {
    let field = |name: &str| node.child_by_field_name(name);
    let is_and = field("operator").is_some_and(|own| node_kind(own) == "and");
    match (node_kind(node), field("left"), field("right")) {
        ("boolean_operator", Some(left), Some(right)) if is_and => {
            [left, right].into_iter().flat_map(both).collect()
        }
        ("parenthesized_expression", ..) => {
            children(node).first().map_or(vec![node], |own| both(*own))
        }
        _ => vec![node],
    }
}

impl Maker<'_> {
    /// The guards of an `if` with its `elif` and its `else`. A part that leaves
    /// the function guards the lines after it.
    pub(super) fn guards(&mut self, node: Node<'_>) {
        let mut cursor = node.walk();
        let others = node.children_by_field_name("alternative", &mut cursor);
        let parts: Vec<Node<'_>> = [node].into_iter().chain(others).collect();
        let is_top = node
            .parent()
            .and_then(|own| own.parent())
            .is_some_and(|own| node_kind(own) == "function_definition");
        let hears_saved = parts.iter().any(|part| {
            let own = part.child_by_field_name("condition");
            own.is_some_and(|own| text(own, self.source).contains("created"))
        });
        self.filled(node, is_top);
        for (place, part) in parts.iter().enumerate() {
            let field = |name: &str| part.child_by_field_name(name);
            let (Some(condition), Some(body)) = (field("condition"), field("consequence")) else {
                continue;
            };
            let at = line_of(condition);
            let own = text(condition, self.source).replace('\'', "\"");
            if hears_saved && own.contains("kwargs.get(\"action\")") {
                self.guard(&Asks::Join, true, (at, line_of(body), last_line(body)));
            }
            // `created and ready`: the body runs only when both are true.
            let all = both(condition);
            let is_one = all.len() == 1;
            let mut tests: Vec<Test> = Vec::new();
            for (place, own) in all.iter().enumerate() {
                let Some((asks, is)) = self.test(*own) else {
                    continue;
                };
                // The next conditions too, when they have lines of their own.
                let next = all.get(place + 1).map(|own| line_of(*own));
                let first = next.filter(|line| *line > line_of(*own));
                let first = first.unwrap_or_else(|| line_of(body));
                self.guard(&asks, is, (at, first, last_line(body)));
                tests.push((asks, is));
            }
            let ([(asks, is)], true) = (tests.as_slice(), is_one) else {
                continue;
            };
            for own in &parts[place + 1..] {
                self.guard(asks, !is, (at, line_of(*own) + 1, last_line(*own)));
            }
            let leaves = children(body).last().is_some_and(|own| {
                matches!(node_kind(*own), "return_statement" | "raise_statement")
            });
            if leaves && is_top {
                let end = self.found.functions[self.at].end;
                self.guard(asks, !is, (at, last_line(node) + 1, end));
            }
        }
    }

    pub(super) fn guard(&mut self, asks: &Asks, is: bool, lines: (u32, u32, u32)) {
        if lines.1 <= lines.2 {
            self.found.functions[self.at].guards.push(Guard {
                asks: asks.clone(),
                is,
                lines,
            });
        }
    }

    fn test(&mut self, node: Node<'_>) -> Option<Test> {
        if let Some(is) = self.asks_new(node) {
            return Some((Asks::New, is));
        }
        if let Some(own) = self.asks_held(node).or_else(|| self.asks_given(node)) {
            return Some(own);
        }
        match node_kind(node) {
            "not_operator" => {
                let (asks, is) = self.test(node.child_by_field_name("argument")?)?;
                Some((asks, !is))
            }
            "parenthesized_expression" => self.test(*children(node).first()?),
            "comparison_operator" => self.compared(node).or_else(|| self.of_model(node)),
            "call" => self.asked(node).or_else(|| self.of_model(node)),
            "identifier" if self.key(node).is_some_and(|key| self.joins.contains(&key)) => {
                Some((Asks::Join, true))
            }
            _ => self.flagged(node).or_else(|| self.of_model(node)),
        }
    }

    fn flagged(&self, node: Node<'_>) -> Option<Test> {
        let name = text(node, self.source);
        let mut all = self.found.functions[self.at].parameters.iter();
        all.any(|own| own.flag.is_some() && own.name == name)
            .then(|| (Asks::Flag(name.to_owned()), true))
    }

    fn compared(&mut self, node: Node<'_>) -> Option<Test> {
        let [left, right] = children(node)[..] else {
            return None;
        };
        let sign = self.source.get(left.end_byte()..right.start_byte())?;
        let is = match sign.split_whitespace().collect::<Vec<_>>()[..] {
            ["==" | "in" | "is"] => true,
            ["!="] | ["not", "in"] | ["is", "not"] => false,
            _ => return None,
        };
        let own = text(left, self.source).replace('\'', "\"");
        let is_method = METHOD.contains(&own.as_str());
        if is_method && text(right, self.source).ends_with("SAFE_METHODS") {
            let all = ["GET", "HEAD", "OPTIONS"].map(str::to_owned);
            return Some((Asks::Method(all.into()), is));
        }
        if is_method || ACTION.contains(&own.as_str()) {
            let all = match node_kind(right) {
                "string" => vec![right],
                "list" | "set" | "tuple" => children(right),
                _ => return None,
            };
            let word = |own: &Node<'_>| {
                let own = (node_kind(*own) == "string").then(|| text(*own, self.source))?;
                Some(own.trim_matches(['"', '\'']).to_owned())
            };
            let all: Vec<String> = all.iter().map(word).collect::<Option<_>>()?;
            let asks = if is_method {
                Asks::Method
            } else {
                Asks::Action
            };
            return (!all.is_empty()).then_some((asks(all), is));
        }
        if ["sender", "type(instance)", "instance.__class__"].contains(&own.as_str()) {
            return Some((Asks::Sender(self.ex(right, 0)), is));
        }
        let is_name = node_kind(left) == "identifier" && is_class(text(right, self.source));
        is_name.then_some((Asks::Class, is))
    }

    /// `hasattr(instance, "to_dict")`, `isinstance(instance, Check)`.
    fn asked(&mut self, node: Node<'_>) -> Option<Test> {
        let name = text(node.child_by_field_name("function")?, self.source);
        let [on, what] = children(node.child_by_field_name("arguments")?)[..] else {
            return None;
        };
        if !["instance", "sender"].contains(&text(on, self.source)) {
            return None;
        }
        match name {
            "hasattr" if node_kind(what) == "string" => {
                let name = text(what, self.source).trim_matches(['"', '\'']);
                Some((Asks::Has(name.to_owned()), true))
            }
            "isinstance" | "issubclass" => Some((Asks::Sender(self.ex(what, 0)), true)),
            _ => None,
        }
    }

    /// A question about the model in a function that hears a signal.
    fn of_model(&self, node: Node<'_>) -> Option<Test> {
        let first = self.found.functions[self.at].parameters.first();
        if first.is_none_or(|own| own.name != "sender") {
            return None;
        }
        let mut front = vec![node];
        while let Some(own) = front.pop() {
            let name = text(own, self.source);
            let in_call = own
                .parent()
                .is_some_and(|own| node_kind(own) == "argument_list");
            if name == "sender" || name == "instance._meta" || in_call && name == "instance" {
                return Some((Asks::Model, true));
            }
            front.extend(children(own));
        }
        None
    }
}
