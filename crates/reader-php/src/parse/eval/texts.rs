use tree_sitter::Node;

use super::super::path::{Constants, Start, fixed};
use super::super::text;
use super::super::value::{HOLE, Root, Value};
use super::Eval;

impl Eval<'_, '_> {
    /// `base_path('routes/x.php')`.
    pub(super) fn base_path(&mut self, node: Node<'_>, room: usize) -> Option<Value> {
        let function = text(node.child_by_field_name("function")?, self.source);
        if function.trim_start_matches('\\') != "base_path" {
            return None;
        }
        let args = self.args(node, room - 1);
        let path = args
            .first()
            .map_or_else(String::new, |arg| arg.value.open());
        Some(Value::Path(Root::App, path))
    }

    /// A text with its holes: a string, `a . b`, `__DIR__ . '/x'`.
    pub(super) fn text(&mut self, node: Node<'_>, room: usize) -> Value {
        let mut right = Vec::new();
        let mut first = node;
        while first.kind() == "binary_expression" {
            let sign = first.child_by_field_name("operator");
            let sides = (
                first.child_by_field_name("left"),
                first.child_by_field_name("right"),
            );
            let (Some(sign), (Some(a), Some(b))) = (sign, sides) else {
                return Value::Other;
            };
            if text(sign, self.source) != "." {
                break;
            }
            right.push(b);
            first = a;
        }
        let mut start = match first.kind() {
            "string" | "encapsed_string" => Value::Text(self.string(first)),
            "binary_expression" => Value::Other,
            "name" => match text(first, self.source) {
                "__DIR__" => Value::Path(Root::Dir(0), String::new()),
                "DIRECTORY_SEPARATOR" | "DS" => Value::Text("/".to_owned()),
                _ => Value::Other,
            },
            _ => self
                .directory(first)
                .unwrap_or_else(|| self.value(first, room - 1)),
        };
        if right.is_empty() {
            return start;
        }
        for node in right.into_iter().rev() {
            let next = match self.value(node, room - 1) {
                // `X::class . '::show'`.
                Value::Class(name) => name,
                other => other.open(),
            };
            match &mut start {
                Value::Text(text) | Value::Path(_, text) | Value::Class(text) => {
                    push(text, &next);
                }
                _ => {
                    let mut text = HOLE.to_string();
                    push(&mut text, &next);
                    start = Value::Text(text);
                }
            }
            if let Value::Class(text) = &start {
                start = Value::Text(text.clone());
            }
        }
        start
    }

    /// `dirname(__DIR__)`.
    fn directory(&self, node: Node<'_>) -> Option<Value> {
        let path = fixed(node, self.source, &Constants::new())?;
        match path.start {
            Start::Dir(up) => Some(Value::Path(Root::Dir(up), path.path)),
            Start::Plain => None,
        }
    }

    fn string(&self, node: Node<'_>) -> String {
        let mut value = String::new();
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            let written = text(child, self.source);
            match (child.kind(), written) {
                ("string_content", _) => value.push_str(written),
                ("escape_sequence", "\\\\") => value.push('\\'),
                ("escape_sequence", "\\'" | "\\\"" | "\\$") => value.push_str(&written[1..]),
                ("escape_sequence", "\\n") => value.push('\n'),
                _ => push(&mut value, &HOLE.to_string()),
            }
        }
        value
    }
}

/// Adds a text; two holes together are one.
fn push(text: &mut String, next: &str) {
    let next = if text.ends_with(HOLE) {
        next.trim_start_matches(HOLE)
    } else {
        next
    };
    text.push_str(next);
}
