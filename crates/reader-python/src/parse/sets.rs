use tree_sitter::Node;

use super::expr::{Call, Eval, Expr};
use super::walk::Walk;
use super::web::Set;
use super::{bare, line_of, text};

/// The longest text of a name that a path can use.
const TEXT: usize = 160;

/// True for a value that a route, a command or a tool can need.
fn matters(value: &Expr, top: bool) -> bool {
    match value {
        Expr::Text(text) => top && text.len() <= TEXT && !text.contains(char::is_whitespace),
        Expr::Join(parts) => {
            parts.len() <= 8 && (top || parts.iter().any(is_routes)) || parts.iter().any(is_routes)
        }
        Expr::Name(_) => top,
        Expr::Call(call) => {
            let last = call.last();
            last.starts_with(|c: char| c.is_ascii_uppercase())
                || last == "as_view"
                || last.contains("app")
                || last.contains("router")
                || is_routes(value)
                || has_view(value)
        }
        other => is_routes(other),
    }
}

/// True for a view in its wrappers: `login_required(Orders.as_view())`.
fn has_view(value: &Expr) -> bool {
    matches!(value, Expr::Call(call)
        if call.last() == "as_view" || call.args.iter().any(has_view))
}

/// True for a list that holds a route of Django.
fn is_routes(value: &Expr) -> bool {
    match value {
        Expr::Call(call) => {
            matches!(
                call.last(),
                "path" | "re_path" | "url" | "include" | "i18n_patterns" | "format_suffix_patterns"
            )
        }
        Expr::List(items) | Expr::Join(items) | Expr::Either(items) => items.iter().any(is_routes),
        Expr::Star(inner) => is_routes(inner),
        _ => false,
    }
}

impl Walk<'_> {
    pub(super) fn eval<T>(&mut self, read: impl FnOnce(&mut Eval<'_>) -> T) -> T {
        read(&mut Eval {
            source: self.source,
            names: &self.names,
            left: &mut self.left,
        })
    }

    /// `name = value`; the value of a routes list, a maker or a text.
    pub(super) fn set(&mut self, node: Node<'_>, choice: bool, above: &[&'static str]) {
        let (Some(left), Some(right)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("right"),
        ) else {
            return;
        };
        if !matches!(left.kind(), "identifier" | "attribute") {
            return;
        }
        let kind = bare(right).kind();
        if !matches!(
            kind,
            "string"
                | "concatenated_string"
                | "binary_operator"
                | "call"
                | "list"
                | "tuple"
                | "identifier"
                | "attribute"
                | "conditional_expression"
        ) {
            return;
        }
        let in_class = above.contains(&"class_definition");
        let top = !in_class && !above.contains(&"function_definition");
        let name = text(left, self.source);
        // A list of numbers or of words is no list of routes.
        let routes = text(right, self.source).contains("path(")
            || text(right, self.source).contains("url(")
            || text(right, self.source).contains("include(");
        // `ALL_METHODS = ["GET", "POST"]`.
        let verbs = matches!(kind, "list" | "tuple")
            && ["\"GET\"", "'GET'", "\"POST\"", "'POST'"]
                .iter()
                .any(|verb| text(right, self.source).contains(verb));
        if matches!(kind, "list" | "tuple" | "binary_operator") && !routes && !top {
            return;
        }
        if matches!(kind, "list" | "tuple") && !routes && !verbs && !name.contains("urlpatterns") {
            return;
        }
        let value = self.eval(|eval| eval.expr(right));
        if matters(&value, top) || verbs || name.ends_with("urlpatterns") {
            self.file.web.sets.push(Set {
                name: name.to_owned(),
                value,
                line: line_of(node),
                choice,
                add: node.kind() == "augmented_assignment",
            });
        }
    }

    /// `for router in (users.router, orders.router):`
    pub(super) fn each_of(&mut self, node: Node<'_>) {
        if let (Some(left), Some(right)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("right"),
        ) && left.kind() == "identifier"
            && matches!(right.kind(), "list" | "tuple")
        {
            let value = self.eval(|eval| eval.expr(right));
            let items = value.items();
            let named = |item: &Expr| matches!(item, Expr::Name(_) | Expr::Call(_));
            if items.iter().all(named) {
                self.file.web.sets.push(Set {
                    name: text(left, self.source).to_owned(),
                    value: Expr::Each(Box::new(value)),
                    line: line_of(node),
                    choice: false,
                    add: false,
                });
            }
        }
    }

    /// `def setup(app: FastAPI)`: the parameter is an app.
    pub(super) fn parameter(&mut self, node: Node<'_>) {
        let (Some(name), Some(kind)) = (node.named_child(0), node.child_by_field_name("type"))
        else {
            return;
        };
        let Some(inner) = kind.named_child(0) else {
            return;
        };
        if let Some(full) = self.names.full(inner, self.source)
            && matches!(
                full.rsplit('.').next(),
                Some("FastAPI" | "APIRouter" | "Flask" | "Blueprint" | "FastMCP" | "MCPServer")
            )
            && name.kind() == "identifier"
        {
            self.file.web.sets.push(Set {
                name: text(name, self.source).to_owned(),
                value: Expr::Call(Box::new(Call {
                    name: full,
                    line: line_of(node),
                    ..Call::default()
                })),
                line: line_of(node),
                choice: true,
                add: false,
            });
        }
    }
}
