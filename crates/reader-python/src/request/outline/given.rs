//! The values that only some callers give: `timer = kwargs.get("timer", None)`.
//! The map does not know which caller gives one, so the lines that wait for it
//! are of no request (D1159).

use tree_sitter::Node;

use super::Asks;
use super::body::Maker;
use super::guards::Test;
use crate::parse::{children, line_of, node_kind, text};

/// The flag of `post_save`.
const CREATED: [&str; 4] = [
    "created",
    "kwargs[\"created\"]",
    "kwargs.get(\"created\")",
    "kwargs.get(\"created\", False)",
];
/// What a method asks for a new row, and for one that the table has.
const NEW: [&str; 3] = ["self._state.adding", "self.id is None", "self.pk is None"];
const OLD: [&str; 6] = [
    "bool(self.id)",
    "bool(self.pk)",
    "self.id",
    "self.id is not None",
    "self.pk",
    "self.pk is not None",
];

/// A name of a function, or a name of a class: `self.timer`.
pub(super) type Given = (Option<usize>, usize, String);

impl Maker<'_> {
    pub(super) fn key(&self, node: Node<'_>) -> Option<Given> {
        let name = text(node, self.source).to_owned();
        let class = self.found.functions[self.at].class;
        match node_kind(node) {
            "identifier" => Some((None, self.at, name)),
            "attribute" if name.starts_with("self.") => Some((Some(class?), 0, name)),
            _ => None,
        }
    }

    /// The name in `kwargs.get("timer")` and in `kwargs.pop("timer", None)`.
    fn choice(&self, node: Node<'_>) -> Option<String> {
        let field = |name: &str| node.child_by_field_name(name);
        let (Some(to), Some(list)) = (field("function"), field("arguments")) else {
            return None;
        };
        let mut all = self.found.functions[self.at].parameters.iter();
        // The address of a request gives the ones of a view.
        if all.any(|own| own.name == "request") {
            return None;
        }
        let name = match (text(to, self.source), children(list).as_slice()) {
            ("kwargs.get", [name]) => *name,
            ("kwargs.get" | "kwargs.pop", [name, or]) if node_kind(*or) == "none" => *name,
            _ => return None,
        };
        Some(text(name, self.source).trim_matches(['"', '\'']).to_owned())
    }

    /// Keeps which names have such a value. `timer = None` says nothing, and a
    /// value that is made on lines that wait for one is one too.
    pub(super) fn keep_given(&mut self, left: Node<'_>, right: Node<'_>) {
        let Some(key) = self.key(left) else {
            return;
        };
        self.changed.insert(key.clone());
        if node_kind(right) == "none" {
            return;
        }
        match self.asks_new(right) {
            Some(is) => self.news.insert(key.clone(), is),
            None => self.news.remove(&key),
        };
        let line = line_of(right);
        if node_kind(right) == "true" {
            // `m2m_changed = True` on the lines of a relation that changes.
            let mut guards = self.found.functions[self.at].guards.iter();
            if guards.any(|own| own.asks == Asks::Join && own.has(line)) {
                self.joins.insert(key.clone());
            }
        }
        let guards = &self.found.functions[self.at].guards;
        let waits = guards.iter().find_map(|own| match &own.asks {
            Asks::Given(name) if own.is && own.has(line) => Some(name.clone()),
            _ => None,
        });
        match waits.or_else(|| self.choice(right)) {
            Some(name) => self.given.insert(key, name),
            None => self.given.remove(&key),
        };
    }

    /// `if shop is None: shop = example()`: the lines after it that use `shop`,
    /// and the ones of the `else`.
    pub(super) fn filled(&mut self, node: Node<'_>, is_top: bool) {
        let field = |name: &str| node.child_by_field_name(name);
        let (Some(condition), Some(body)) = (field("condition"), field("consequence")) else {
            return;
        };
        let Some(name) = text(condition, self.source).strip_suffix(" is None") else {
            return;
        };
        let mut all = self.found.functions[self.at].parameters.iter();
        if !is_top || !all.any(|own| own.name == name && own.is_none) {
            return;
        }
        let value = children(body).into_iter().find_map(|own| {
            let own = *children(own).first()?;
            let left = own.child_by_field_name("left")?;
            let right = own.child_by_field_name("right")?;
            (text(left, self.source) == name && node_kind(right) == "call").then_some(right)
        });
        let Some(value) = value else {
            return;
        };
        let asks = Asks::Filled(name.to_owned(), self.ex(value, 0));
        let at = line_of(condition);
        let last = |node: Node<'_>| u32::try_from(node.end_position().row + 1).unwrap_or(u32::MAX);
        let mut next = node.next_named_sibling();
        while let Some(own) = next {
            if self.names(own, name) {
                self.guard(&asks, true, (at, line_of(own), last(own)));
            }
            next = own.next_named_sibling();
        }
        if let Some(other) = field("alternative") {
            self.guard(&asks, true, (at, line_of(other) + 1, last(other)));
        }
    }

    fn names(&self, node: Node<'_>, name: &str) -> bool {
        node_kind(node) == "identifier" && text(node, self.source) == name
            || children(node).into_iter().any(|own| self.names(own, name))
    }

    /// Is the row a new one? `created` in a function of a signal; `not self.pk`
    /// and `self._state.adding` in a method. Some false for the opposite.
    pub(super) fn asks_new(&self, node: Node<'_>) -> Option<bool> {
        let own = text(node, self.source).replace('\'', "\"");
        let first = self.found.functions[self.at].parameters.first();
        match first.map(|own| own.name.as_str()) {
            Some("sender") if CREATED.contains(&own.as_str()) => return Some(true),
            Some("self") if NEW.contains(&own.as_str()) => return Some(true),
            Some("self") if OLD.contains(&own.as_str()) => return Some(false),
            _ => {}
        }
        match node_kind(node) {
            "not_operator" => {
                let inner = node.child_by_field_name("argument")?;
                self.asks_new(inner).map(|own| !own)
            }
            "parenthesized_expression" => self.asks_new(*children(node).first()?),
            _ => self.news.get(&self.key(node)?).copied(),
        }
    }

    pub(super) fn asks_given(&self, node: Node<'_>) -> Option<Test> {
        let is = |own: Node<'_>| {
            let known = || self.given.get(&self.key(own)?).cloned();
            self.choice(own).or_else(known).map(Asks::Given)
        };
        if node_kind(node) != "comparison_operator" {
            let said = || self.said(node).map(|asks| (asks, true));
            return is(node).map(|asks| (asks, true)).or_else(said);
        }
        let [left, right] = children(node)[..] else {
            return None;
        };
        let sign = self.source.get(left.end_byte()..right.start_byte())?;
        let sign: Vec<&str> = sign.split_whitespace().collect();
        let is_given = match (sign.as_slice(), node_kind(right)) {
            (["is"], "none") => false,
            (["is", "not"], "none") => true,
            _ => return None,
        };
        let said = || self.said(left).map(|asks| (asks, is_given));
        is(left).map(|asks| (asks, is_given)).or_else(said)
    }

    /// `self.instance.pk`, `self.instance is None`.
    pub(super) fn asks_held(&self, node: Node<'_>) -> Option<Test> {
        let own = text(node, self.source);
        let (own, is) = match own.strip_suffix(" is None") {
            Some(own) => (own, false),
            None => (own.strip_suffix(" is not None").unwrap_or(own), true),
        };
        match own {
            "self.instance" => Some((Asks::Held(true), is)),
            "self.instance.id" | "self.instance.pk" => Some((Asks::Held(false), is)),
            "self.instance._state.adding" => Some((Asks::Held(false), !is)),
            _ => None,
        }
    }

    /// A parameter that is `None` when a call does not give it. The address of
    /// a request gives the ones of a view.
    fn said(&self, node: Node<'_>) -> Option<Asks> {
        let name = text(node, self.source);
        let all = &self.found.functions[self.at].parameters;
        let is_open = !self.changed.contains(&self.key(node)?);
        let is_own = is_open && all.iter().any(|own| own.name == name && own.is_none);
        let is_view = || all.iter().any(|own| own.name == "request");
        (is_own && !is_view()).then(|| Asks::Said(name.to_owned()))
    }
}
