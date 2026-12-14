//! The pattern `net-http-route` (05c, "net/http routes"): the calls
//! `http.HandleFunc`, `http.Handle`, and `<mux>.HandleFunc`,
//! `<mux>.Handle` on a mux that the receiver rule knows.

use ikarita_model::{Budget, Gives, Interface, PatternFound, PatternItem, Place};

use super::node::{is_qualified, line, method_call, nodes, string_literal, text, unparen};
use super::receiver::{Known, Rule};
use super::{GoPattern, GoUnit};

/// The entry of a pattern that is not a string literal or cannot be read.
pub(crate) const UNREADABLE: &str = "net/http route patterns that the map cannot read";

fn is_net_http(path: &str) -> bool {
    path == "net/http"
}

const RULE: Rule = Rule {
    library: is_net_http,
    types: &["ServeMux"],
    constructors: &["NewServeMux"],
};

pub(crate) struct NetHttpRoute;

/// The label of a Go 1.22 pattern of `net/http` (05c, "The pattern of a
/// route"), or `None` when it cannot be read.
pub(crate) fn route_label(value: &str) -> Option<String> {
    let (method, rest) = match value.find([' ', '\t']) {
        Some(at) => (&value[..at], value[at..].trim_start_matches([' ', '\t'])),
        None => ("", value),
    };
    if !rest.contains('/') {
        return None;
    }
    let method = if method.is_empty() { "ANY" } else { method };
    Some(format!("{method} {rest}"))
}

impl GoPattern for NetHttpRoute {
    fn id(&self) -> &'static str {
        "net-http-route"
    }

    fn gives(&self) -> Gives {
        Gives::Entry(Interface::Rest)
    }

    fn library(&self) -> Option<fn(&str) -> bool> {
        None
    }

    fn find(&self, unit: &GoUnit, budget: &mut Budget) -> PatternFound {
        let known = Known::of(unit, &RULE);
        let mut found = PatternFound::default();
        for file in &unit.files {
            let Some(syntax) = file.syntax() else {
                continue;
            };
            let source = syntax.source.as_str();
            let local = syntax.names(is_net_http);
            let default_mux = |node| is_qualified(node, source, &local, &["DefaultServeMux"]);
            for node in nodes(syntax.tree.root_node()) {
                let Some((method, operand, arguments)) = method_call(node, source) else {
                    continue;
                };
                if !matches!(method, "HandleFunc" | "Handle") || arguments.len() != 2 {
                    continue;
                }
                let operand = unparen(operand);
                let package = operand.kind() == "identifier"
                    && local.iter().any(|name| name == text(operand, source));
                if !package && !known.is_known(operand, source) && !default_mux(operand) {
                    continue;
                }
                let pattern = arguments[0];
                let label = string_literal(pattern, source).and_then(|value| route_label(&value));
                let place = Place::line(&file.path, line(pattern));
                match label {
                    Some(label) => {
                        if !budget.item(label.len()) {
                            return found;
                        }
                        found.items.push(PatternItem { label, place });
                    }
                    None => found.entry(UNREADABLE, place),
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests;
