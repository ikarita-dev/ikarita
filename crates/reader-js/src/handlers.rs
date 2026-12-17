//! The handlers of a JavaScript Worker (21c, "The handlers of a
//! JavaScript Worker"; D282): each method or property `fetch`,
//! `scheduled`, `queue` or `email` of the `export default` of a file, an
//! object literal or a class. The reader keeps them only for the `main` of
//! a Wrangler file (the pattern `js-worker-handler`).

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::parse::{line_of, text};

/// The names of the handlers of a Worker.
const NAMES: [&str; 4] = ["fetch", "scheduled", "queue", "email"];

/// One handler: its name and the line of its method or property.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Handler {
    pub name: String,
    pub line: u32,
}

/// The handlers of the `export default` among the nodes at the top of a
/// file, in the order of the file.
pub(crate) fn handlers(top: &[Node<'_>], source: &str) -> Vec<Handler> {
    let mut found = Vec::new();
    for node in top.iter().filter(|node| node.kind() == "export_statement") {
        let mut cursor = node.walk();
        if !node
            .children(&mut cursor)
            .any(|child| child.kind() == "default")
        {
            continue;
        }
        let Some(value) = node
            .child_by_field_name("value")
            .or_else(|| node.child_by_field_name("declaration"))
        else {
            continue;
        };
        let members = match value.kind() {
            "object" => Some(value),
            "class" | "class_declaration" => value.child_by_field_name("body"),
            _ => None,
        };
        let Some(members) = members else {
            continue;
        };
        let mut inner = members.walk();
        for member in members.named_children(&mut inner) {
            let key = match member.kind() {
                "pair" => member.child_by_field_name("key"),
                "method_definition" => member.child_by_field_name("name"),
                "field_definition" => member.child_by_field_name("property"),
                "shorthand_property_identifier" => Some(member),
                _ => None,
            };
            let name = key.map(|key| text(key, source)).unwrap_or_default();
            if NAMES.contains(&name) {
                found.push(Handler {
                    name: name.to_owned(),
                    line: line_of(member),
                });
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use crate::parse::JsParser;

    fn names(path: &str, source: &str) -> Vec<(String, u32)> {
        let mut parser = JsParser::new().expect("the grammars");
        parser
            .read(path, source)
            .handlers
            .into_iter()
            .map(|handler| (handler.name, handler.line))
            .collect()
    }

    #[test]
    fn an_object_a_class_and_a_property_give_their_handlers() {
        let object = "import app from './app';\nexport default {\n  fetch: app.fetch,\n  async scheduled(event, env) {},\n  queue,\n  other() {},\n};\n";
        assert_eq!(
            names("src/index.ts", object),
            [
                ("fetch".to_owned(), 3),
                ("scheduled".to_owned(), 4),
                ("queue".to_owned(), 5)
            ]
        );
        let class =
            "export default class Worker {\n  async fetch(request) {}\n  email = () => {};\n}\n";
        assert_eq!(
            names("src/index.js", class),
            [("fetch".to_owned(), 2), ("email".to_owned(), 3)]
        );
        assert!(names("src/index.ts", "const app = {};\nexport default app;\n").is_empty());
        assert!(names("src/a.ts", "export const fetch = 1;\n").is_empty());
    }
}
