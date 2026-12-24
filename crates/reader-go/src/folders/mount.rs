//! The path where a Go program serves a folder (28a, D718): from the call around the file server, through `http.StripPrefix`, the call of the router and one name.

use tree_sitter::Node;

use super::Look;
use crate::patterns::{call_name, items, text};

/// Where a file server is on the site.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Mount {
    /// The part of the URL that goes away before the name of the file:
    /// the empty text for none.
    pub strip: String,
}

impl Mount {
    /// The URL of a folder below the folder of the file server.
    pub(crate) fn path(&self, below: &str) -> String {
        let mut whole = String::new();
        for piece in self.strip.split('/').chain(below.split('/')) {
            if !piece.is_empty() && piece != "." {
                whole.push('/');
                whole.push_str(piece);
            }
        }
        if whole.is_empty() {
            "/".to_owned()
        } else {
            whole
        }
    }
}

/// The route of a router, with no wildcard at its end and no method before
/// it; `None` for a text that is no route.
fn route(text: &str) -> Option<&str> {
    let path = text.rsplit_once(' ').map_or(text, |(_, path)| path);
    let end = path.find(['*', '{', ':']).unwrap_or(path.len());
    path.starts_with('/').then(|| &path[..end])
}

impl<'t> Look<'t> {
    /// The mount of a value: the calls around it, then the calls that get
    /// the name that holds it. `None` when the code does not say it by a
    /// fixed text.
    pub(super) fn mounted(&self, node: Node<'t>) -> Option<Mount> {
        self.climb(node, true)
    }

    fn climb(&self, node: Node<'t>, names: bool) -> Option<Mount> {
        let mut at = node;
        loop {
            let parent = at.parent()?;
            match parent.kind() {
                "argument_list" => {
                    let call = parent.parent()?;
                    if let Some(found) = self.mount_of(call, at) {
                        return found;
                    }
                    at = call;
                }
                "parenthesized_expression"
                | "expression_list"
                | "literal_element"
                | "keyed_element"
                | "literal_value"
                | "composite_literal"
                | "unary_expression" => {
                    at = parent;
                }
                "short_var_declaration" | "var_spec" | "assignment_statement" if names => {
                    let left = if parent.kind() == "var_spec" {
                        parent.child_by_field_name("name")?
                    } else {
                        *items(parent.child_by_field_name("left")?).first()?
                    };
                    let name = text(left, self.source);
                    let used = self.arguments.get(name)?;
                    return used
                        .iter()
                        .filter(|used| {
                            self.binding(**used, name)
                                .is_some_and(|(_, value)| contains(value, node))
                        })
                        .find_map(|used| self.climb(*used, false));
                }
                _ => return None,
            }
        }
    }

    /// What a call says of the value `at` in its arguments: `Some(None)`
    /// when the path is not a fixed text, `None` when the call says nothing.
    fn mount_of(&self, call: Node<'t>, at: Node<'t>) -> Option<Option<Mount>> {
        let (_, name) = call_name(call, self.source)?;
        let arguments = items(call.child_by_field_name("arguments")?);
        let first = arguments.first().copied()?;
        let plain = |strip: &str| {
            Some(Some(Mount {
                strip: strip.to_owned(),
            }))
        };
        if first.id() == at.id() {
            // `router.PathPrefix("/static/").Handler(files)`.
            let route = (name == "Handler").then(|| self.prefix_of(call))?;
            return match route {
                Some(_) => plain(""),
                None => Some(None),
            };
        }
        match name {
            "StripPrefix" => Some(self.fixed(first).map(|strip| Mount { strip })),
            // The router takes the route off before the name of the file.
            "StaticFS" | "Static" | "Serve" | "Use" => {
                Some(self.route(call, first).map(|strip| Mount { strip }))
            }
            _ => {
                let text = self.fixed(first)?;
                let path = route(&text)?;
                // The file server of Fiber takes the route off too.
                if self.uses("github.com/gofiber/fiber") {
                    return plain(path);
                }
                plain("")
            }
        }
    }

    /// The text of `PathPrefix("/static/")` before a `.Handler(…)`.
    fn prefix_of(&self, call: Node<'t>) -> Option<String> {
        let (operand, _) = call_name(call, self.source)?;
        let before = operand?;
        let (_, name) = call_name(before, self.source)?;
        if !matches!(name, "PathPrefix" | "Path" | "Handle") {
            return None;
        }
        self.fixed(*items(before.child_by_field_name("arguments")?).first()?)
    }

    /// The route of a call on a router; `None` on a group, whose own path
    /// the call does not say.
    pub(super) fn route(&self, call: Node<'t>, first: Node<'t>) -> Option<String> {
        let (operand, _) = call_name(call, self.source)?;
        if let Some(operand) = operand.filter(|operand| operand.kind() == "identifier")
            && let Some((_, value)) = self.binding(call, text(operand, self.source))
            && call_name(value, self.source).is_some_and(|(_, name)| name == "Group")
        {
            return None;
        }
        let text = self.fixed(first)?;
        Some(
            Mount {
                strip: route(&text)?.to_owned(),
            }
            .path(""),
        )
    }

    /// True when the value goes into a file server of `net/http`, also
    /// through one name.
    pub(super) fn goes_to_http(&self, node: Node<'t>) -> bool {
        const SERVERS: [&str; 5] = [
            "FileServer",
            "FS",
            "FileServerFS",
            "StaticFS",
            "ServeFileFS",
        ];
        let into = |node: Node<'t>| {
            let mut at = node;
            while let Some(list) = at.parent().filter(|p| p.kind() == "argument_list") {
                let Some(call) = list.parent() else {
                    return false;
                };
                if call_name(call, self.source).is_some_and(|(_, name)| SERVERS.contains(&name)) {
                    return true;
                }
                at = call;
            }
            false
        };
        if into(node) {
            return true;
        }
        let holder = node.parent().filter(|p| p.kind() == "expression_list");
        let Some(statement) = holder.and_then(|list| list.parent()) else {
            return false;
        };
        let left = statement
            .child_by_field_name("left")
            .and_then(|list| items(list).first().copied())
            .or_else(|| statement.child_by_field_name("name"));
        let Some(name) = left.map(|left| text(left, self.source)) else {
            return false;
        };
        self.arguments.get(name).is_some_and(|used| {
            used.iter().any(|used| {
                into(*used)
                    && self
                        .binding(*used, name)
                        .is_some_and(|(_, value)| contains(value, node))
            })
        })
    }
}

fn contains(outer: Node<'_>, inner: Node<'_>) -> bool {
    outer.start_byte() <= inner.start_byte() && inner.end_byte() <= outer.end_byte()
}
