//! The pattern `chi-route` (05c, "chi routes"): the route methods of a
//! chi router that the receiver rule knows, with the prefixes of the
//! `Route` and `Mount` calls around them in the syntax tree.

use std::collections::HashMap;

use ikarita_model::{Budget, Gives, Interface, PatternFound, PatternItem, Place};
use tree_sitter::Node;

use super::node::{Step, is_library, line, method_call, string_literal, unparen, walk};
use super::receiver::{Known, Rule, Summary};
use super::{GoPattern, GoSearch, GoUnit};
use crate::parse::Syntax;
use crate::tags::is_in_family;

/// The entry of a pattern, a prefix or a method that cannot be read.
pub(crate) const UNREADABLE: &str = "chi route patterns that the map cannot read";

fn is_chi(path: &str) -> bool {
    is_library(path, "github.com/go-chi/chi")
}

const RULE: Rule = Rule {
    library: is_chi,
    types: &["Router", "Mux"],
    constructors: &["NewRouter", "NewMux"],
};

/// The methods with two arguments whose name is the method of the label.
const METHODS: [&str; 9] = [
    "Get", "Post", "Put", "Delete", "Patch", "Head", "Options", "Connect", "Trace",
];

pub(crate) struct ChiRoute;

impl GoPattern for ChiRoute {
    fn id(&self) -> &'static str {
        "chi-route"
    }

    fn gives(&self) -> Gives {
        Gives::Entry(Interface::Rest)
    }

    fn library(&self) -> Option<fn(&str) -> bool> {
        // chi turns on for its path, or a path that starts with it and `/`
        // (05c).
        Some(|path| is_in_family(path, "github.com/go-chi/chi"))
    }

    fn search(&self, budget: Budget) -> Box<dyn GoSearch> {
        Box::new(ChiSearch {
            summary: Summary::default(),
            routes: Routes {
                known: Known::default(),
                found: PatternFound::default(),
                prefix: String::new(),
                open: Vec::new(),
                waiting: HashMap::new(),
                stopped: false,
            },
            budget,
        })
    }
}

/// The search of the routes of a package: the receiver rule in the first
/// sweep, the routes in the second.
struct ChiSearch {
    summary: Summary,
    routes: Routes,
    budget: Budget,
}

impl GoSearch for ChiSearch {
    fn sweeps(&self) -> usize {
        2
    }

    fn file(&mut self, sweep: usize, _: usize, path: &str, syntax: &Syntax) {
        if sweep == 0 {
            self.summary.file(syntax, &RULE);
            return;
        }
        let routes = &mut self.routes;
        if routes.stopped {
            return;
        }
        let source = syntax.source.as_str();
        routes.waiting.clear();
        walk(syntax.tree.root_node(), |step| {
            routes.step(step, path, source, &mut self.budget);
        });
    }

    fn after(&mut self, sweep: usize) {
        if sweep == 0 {
            self.routes.known = std::mem::take(&mut self.summary).known();
        }
    }

    fn end(self: Box<Self>, _: &GoUnit) -> (PatternFound, Budget) {
        (self.routes.found, self.budget)
    }
}

struct Routes {
    known: Known,
    found: PatternFound,
    /// The joined literal prefixes around the code, each without one `/`
    /// at its end.
    prefix: String,
    /// The second arguments of `Route` and `Mount` that the walk is in:
    /// the node, the length of the prefix before it, and whether it added
    /// a literal prefix.
    open: Vec<(usize, usize, bool)>,
    /// The prefix of each second argument that the walk has not entered
    /// yet, by node.
    waiting: HashMap<usize, Option<String>>,
    stopped: bool,
}

impl Routes {
    fn known(&self, node: Node<'_>, source: &str) -> bool {
        // A call `<known value>.With(…)` is also a known value.
        let mut at = node;
        loop {
            if self.known.is_known(at, source) {
                return true;
            }
            match method_call(unparen(at), source) {
                Some(("With", operand, _)) => at = operand,
                _ => return false,
            }
        }
    }

    fn step(&mut self, step: Step<'_>, path: &str, source: &str, budget: &mut Budget) {
        if self.stopped {
            return;
        }
        match step {
            Step::Enter(node) => {
                if let Some(prefix) = self.waiting.remove(&node.id()) {
                    let before = self.prefix.len();
                    let literal = prefix.is_some();
                    if let Some(prefix) = prefix {
                        if !budget.bytes(prefix.len()) {
                            self.stopped = true;
                            return;
                        }
                        self.prefix
                            .push_str(prefix.strip_suffix('/').unwrap_or(&prefix));
                    }
                    self.open.push((node.id(), before, literal));
                }
                self.call(node, path, source, budget);
            }
            Step::Leave(node) => {
                if self.open.last().is_some_and(|(id, _, _)| *id == node.id())
                    && let Some((_, before, _)) = self.open.pop()
                {
                    self.prefix.truncate(before);
                }
            }
        }
    }

    fn call(&mut self, node: Node<'_>, path: &str, source: &str, budget: &mut Budget) {
        let Some((method, operand, arguments)) = method_call(node, source) else {
            return;
        };
        let routing = matches!(
            method,
            "Route" | "Mount" | "Method" | "MethodFunc" | "Handle" | "HandleFunc"
        ) || METHODS.contains(&method);
        if !routing || !self.known(operand, source) {
            return;
        }
        let place = |node: Node<'_>| Place::line(path, line(node));
        let (word, pattern) = match (method, arguments.as_slice()) {
            ("Route" | "Mount", [prefix, inside]) => {
                let literal = string_literal(*prefix, source);
                if literal.is_none() {
                    self.found.entry(UNREADABLE, place(*prefix));
                }
                self.waiting.insert(inside.id(), literal);
                return;
            }
            (name, [pattern, _]) if METHODS.contains(&name) => (name.to_uppercase(), *pattern),
            ("Method" | "MethodFunc", [word, pattern, _]) => match string_literal(*word, source) {
                Some(word) => (word.to_uppercase(), *pattern),
                None => {
                    self.found.entry(UNREADABLE, place(*word));
                    return;
                }
            },
            ("Handle" | "HandleFunc", [pattern, _]) => {
                let Some(value) = string_literal(*pattern, source) else {
                    self.found.entry(UNREADABLE, place(*pattern));
                    return;
                };
                self.route(
                    handle_word(&value),
                    handle_rest(&value),
                    place(*pattern),
                    budget,
                );
                return;
            }
            _ => return,
        };
        match string_literal(pattern, source) {
            Some(value) => self.route(word, &value, place(pattern), budget),
            None => self.found.entry(UNREADABLE, place(pattern)),
        }
    }

    fn route(&mut self, word: String, pattern: &str, place: Place, budget: &mut Budget) {
        if !pattern.starts_with('/') {
            self.found.entry(UNREADABLE, place);
            return;
        }
        let literal_prefix = self.open.iter().any(|(_, _, literal)| *literal);
        let full = if pattern == "/" && literal_prefix && !self.prefix.is_empty() {
            self.prefix.clone()
        } else {
            format!("{}{pattern}", self.prefix)
        };
        if !budget.item(word.len() + 1 + full.len()) {
            self.stopped = true;
            return;
        }
        self.found.items.push(PatternItem {
            label: format!("{word} {full}"),
            place,
        });
    }
}

/// The method of a `Handle` pattern: the text before the first space or
/// tab, in capitals, or `ANY`.
fn handle_word(value: &str) -> String {
    match value.find([' ', '\t']) {
        Some(at) => value[..at].to_uppercase(),
        None => "ANY".to_owned(),
    }
}

/// The pattern of a `Handle` pattern: the rest after the method, without
/// spaces and tabs at its start.
fn handle_rest(value: &str) -> &str {
    match value.find([' ', '\t']) {
        Some(at) => value[at..].trim_start_matches([' ', '\t']),
        None => value,
    }
}

#[cfg(test)]
mod tests;
