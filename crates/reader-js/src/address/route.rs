//! The calls of a file that can reach a route of its own App: the whole path with a hole for each part that only the run gives, and the small functions of the App that pass a path on to a request.

use std::collections::HashSet;

use ikarita_model::HOLE;
use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{Collector, FUNCTIONS, NAMES, is_request_name};
use crate::parse::{JsFile, fixed_text, line_of, text};

/// The place of the first parameter of a function in a path.
const GIVEN: char = '\u{1}';
/// The most paths of one argument: each branch of a condition gives one.
const PATHS: usize = 8;

/// A call whose first argument is a path from the root of the site.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RouteCall {
    /// `/api/teams/…/members`, without what comes after `?` or `#`.
    pub path: String,
    /// The name that the code calls.
    pub name: String,
    /// True when the name is the name of a request, else the function must be
    /// one of the App that passes a path on.
    pub request: bool,
    pub line: u32,
}

/// A function that passes its first parameter on to a request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Passes {
    pub name: String,
    /// The fixed text before the parameter: `/api`.
    pub before: String,
    /// True for `fetch`: the path is the whole path. Another client can put a
    /// base before it.
    pub whole: bool,
}

/// True for the request that adds nothing to a path.
pub(crate) fn is_whole(name: &str) -> bool {
    matches!(name, "fetch" | "$fetch")
}

/// The name of the first parameter of a function.
fn parameter<'t>(function: Node<'t>, source: &'t str) -> Option<&'t str> {
    let first = function.child_by_field_name("parameter").or_else(|| {
        let all = function.child_by_field_name("parameters")?;
        let first = all.named_child(0)?;
        Some(first.child_by_field_name("pattern").unwrap_or(first))
    })?;
    (first.kind() == "identifier").then(|| text(first, source))
}

/// The name that the file gives to a function: of its declaration, or of the
/// variable that keeps it.
fn name_of<'t>(function: Node<'t>, source: &'t str) -> Option<&'t str> {
    let name = function.child_by_field_name("name").or_else(|| {
        let mut up = function.parent()?;
        // `useCallback(async (path) => …)`.
        if up.kind() == "arguments" {
            up = up.parent()?.parent()?;
        }
        (up.kind() == "variable_declarator").then(|| up.child_by_field_name("name"))?
    })?;
    Some(text(name, source))
}

impl<'t> Collector<'t> {
    /// The function whose first parameter is the name, around a node.
    fn giver(&self, at: Node<'t>, name: &str, source: &'t str) -> Option<Node<'t>> {
        let mut next = at.parent();
        while let Some(node) = next {
            if FUNCTIONS.contains(&node.kind()) && parameter(node, source) == Some(name) {
                return Some(node);
            }
            next = node.parent();
        }
        None
    }

    /// Each text that an expression can be, with its holes. An expression
    /// that is no text at all gives none.
    fn texts(&self, node: Node<'t>, source: &'t str, names: &mut HashSet<&'t str>) -> Vec<String> {
        let first = |node: Node<'t>| node.named_child(0);
        let field = |name: &str| node.child_by_field_name(name);
        let mut inner = |node: Option<Node<'t>>| {
            node.map_or_else(Vec::new, |node| self.texts(node, source, names))
        };
        let mut found = match node.kind() {
            "string" => fixed_text(node, source).into_iter().collect(),
            "template_string" => self.whole_template(node, source, names),
            "ternary_expression" => {
                let mut both = inner(field("consequence"));
                both.extend(inner(field("alternative")));
                both
            }
            "binary_expression" => match field("operator").map(|own| text(own, source)) {
                Some("+") => {
                    let right = inner(field("right"));
                    let right = match right.as_slice() {
                        [one] => one.clone(),
                        _ => HOLE.to_string(),
                    };
                    let left = inner(field("left"));
                    left.iter().map(|left| format!("{left}{right}")).collect()
                }
                Some("??" | "||" | "&&") => inner(field("right")),
                _ => Vec::new(),
            },
            // The key of SWR can be a function.
            "arrow_function" => match field("body") {
                Some(body) if body.kind() == "statement_block" => {
                    let mut cursor = body.walk();
                    let returns: Vec<Node<'t>> = body
                        .named_children(&mut cursor)
                        .filter(|own| own.kind() == "return_statement")
                        .collect();
                    returns
                        .into_iter()
                        .flat_map(|own| inner(first(own)))
                        .collect()
                }
                body => inner(body),
            },
            "call_expression" => {
                let named = field("function").filter(|own| own.kind() == "identifier");
                inner(named.and(field("arguments")).and_then(first))
            }
            "array"
            | "parenthesized_expression"
            | "await_expression"
            | "non_null_expression"
            | "as_expression"
            | "satisfies_expression" => inner(first(node)),
            "identifier" => {
                let name = text(node, source);
                if let Some(value) = self.binding(node, name) {
                    if names.len() >= NAMES || !names.insert(name) {
                        return Vec::new();
                    }
                    let found = self.texts(value, source, names);
                    names.remove(name);
                    found
                } else if self.giver(node, name, source).is_some() {
                    vec![GIVEN.to_string()]
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        };
        found.truncate(PATHS);
        found
    }

    /// The texts of a template: one for each branch of a condition in it.
    fn whole_template(
        &self,
        node: Node<'t>,
        source: &'t str,
        names: &mut HashSet<&'t str>,
    ) -> Vec<String> {
        let mut all = vec![String::new()];
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            let pieces = match child.kind() {
                "string_fragment" => vec![text(child, source).to_owned()],
                "escape_sequence" => vec![crate::literal::escape(text(child, source))],
                _ => self.pieces(child.named_child(0), source, names),
            };
            all = all
                .iter()
                .flat_map(|start| pieces.iter().map(move |piece| format!("{start}{piece}")))
                .take(PATHS)
                .collect();
        }
        all
    }

    /// The texts of one value of a template; a hole for each one that only
    /// the run gives.
    fn pieces(
        &self,
        node: Option<Node<'t>>,
        source: &'t str,
        names: &mut HashSet<&'t str>,
    ) -> Vec<String> {
        let hole = || vec![HOLE.to_string()];
        let Some(node) = node else { return hole() };
        match node.kind() {
            "ternary_expression" => ["consequence", "alternative"]
                .iter()
                .flat_map(|name| self.pieces(node.child_by_field_name(name), source, names))
                .collect(),
            "identifier" => match self.texts(node, source, names) {
                found if found.len() == 1 => found,
                _ => hole(),
            },
            "string" | "template_string" => self.texts(node, source, names),
            _ => hole(),
        }
    }

    /// The calls with a path and the functions that pass one on.
    pub(super) fn routes(&self, source: &'t str, file: &mut JsFile) {
        for call in &self.calls {
            let Some(function) = call.child_by_field_name("function") else {
                continue;
            };
            let name = match function.kind() {
                "identifier" => Some(function),
                "member_expression" => function.child_by_field_name("property"),
                _ => None,
            };
            let Some(name) = name.map(|name| text(name, source)) else {
                continue;
            };
            let request = is_request_name(name);
            if !request && function.kind() != "identifier" {
                continue;
            }
            let first = call
                .child_by_field_name("arguments")
                .and_then(|arguments| arguments.named_child(0));
            let Some(first) = first else { continue };
            for found in self.texts(first, source, &mut HashSet::new()) {
                let end = found.find(['?', '#']).unwrap_or(found.len());
                let path = &found[..end];
                if let Some(before) = path.strip_suffix(GIVEN) {
                    self.pass(name, before, (*call, first), source, file);
                }
                // The parameter can also be one segment of the path.
                let path = path.replace(GIVEN, &HOLE.to_string());
                if path.starts_with('/') && !path.starts_with("//") {
                    file.route_calls.push(RouteCall {
                        path,
                        name: name.to_owned(),
                        request,
                        line: line_of(*call),
                    });
                }
            }
        }
    }

    /// The function around a request that gives it a part of its path.
    fn pass(
        &self,
        request: &str,
        before: &str,
        (call, first): (Node<'t>, Node<'t>),
        source: &'t str,
        file: &mut JsFile,
    ) {
        if !is_request_name(request) || before.contains([HOLE, GIVEN]) {
            return;
        }
        let mut next = call.parent();
        while let Some(node) = next {
            next = node.parent();
            if !FUNCTIONS.contains(&node.kind()) {
                continue;
            }
            let Some(own) = parameter(node, source) else {
                continue;
            };
            let is_in = text(first, source)
                .split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '$')))
                .any(|word| word == own);
            if let Some(name) = name_of(node, source).filter(|_| is_in) {
                file.passes.push(Passes {
                    name: name.to_owned(),
                    before: before.to_owned(),
                    whole: is_whole(request),
                });
                return;
            }
        }
    }
}
