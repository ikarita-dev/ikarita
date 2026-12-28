//! The names that a file exports at its top (22c, "The methods of a
//! route"): `export function GET`, `export async function GET`, `export
//! const GET = …`, `export const { GET, POST } = …`, `export { handler as
//! GET }`, `export { GET } from "./x"`, and the line of `export default`.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::parse::{first_error, line_of, text};

/// One name that the file exports, with the line of its statement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Named {
    pub name: String,
    pub line: u32,
}

/// The names of the exports among the nodes at the top of a file, in the
/// order of the file, and the line of the first `export default`. Of a
/// statement with an error, each name before the error counts: a route with
/// a body that the parser cannot read is still a route (19a, D1109).
pub(crate) fn named(top: &[Node<'_>], source: &str) -> (Vec<Named>, Option<u32>) {
    let mut names = Vec::new();
    let mut default = None;
    for node in top.iter().filter(|node| node.kind() == "export_statement") {
        let line = line_of(*node);
        let error = first_error(*node);
        let is_read = |own: Node<'_>| error.is_none_or(|error| own.end_byte() <= error);
        let mut push = |own: Node<'_>| {
            if is_read(own) {
                names.push(Named {
                    name: text(own, source).to_owned(),
                    line,
                });
            }
        };
        let mut cursor = node.walk();
        let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
        if children
            .iter()
            .any(|child| child.kind() == "default" && is_read(*child))
        {
            default.get_or_insert(line);
            continue;
        }
        if let Some(declaration) = node.child_by_field_name("declaration") {
            declared(declaration, &mut push);
        }
        for clause in children.iter().filter(|c| c.kind() == "export_clause") {
            let mut inner = clause.walk();
            for specifier in clause.named_children(&mut inner) {
                let name = specifier
                    .child_by_field_name("alias")
                    .or_else(|| specifier.child_by_field_name("name"));
                if let Some(name) = name {
                    push(name);
                }
            }
        }
    }
    (names, default)
}

/// The name of a function that a statement at the top declares.
pub(crate) fn function<'s>(node: Node<'_>, source: &'s str) -> Option<&'s str> {
    let own = node.child_by_field_name("declaration").unwrap_or(node);
    let name = match own.kind() {
        "function_declaration" => own.child_by_field_name("name")?,
        "lexical_declaration" => {
            let own = own.named_child(0)?;
            let value = own.child_by_field_name("value")?;
            let is_function = matches!(value.kind(), "arrow_function" | "function_expression");
            own.child_by_field_name("name").filter(|_| is_function)?
        }
        _ => return None,
    };
    Some(text(name, source))
}

/// The names of a declaration after `export`.
pub(crate) fn declared<'t>(declaration: Node<'t>, push: &mut dyn FnMut(Node<'t>)) {
    match declaration.kind() {
        "function_declaration"
        | "generator_function_declaration"
        | "class_declaration"
        | "abstract_class_declaration"
        | "enum_declaration" => {
            if let Some(name) = declaration.child_by_field_name("name") {
                push(name);
            }
        }
        "lexical_declaration" | "variable_declaration" => {
            let mut cursor = declaration.walk();
            for declarator in declaration.named_children(&mut cursor) {
                if let Some(name) = declarator.child_by_field_name("name") {
                    pattern(name, push);
                }
            }
        }
        _ => {}
    }
}

/// The names that a binding pattern binds at its first level.
fn pattern<'t>(node: Node<'t>, push: &mut dyn FnMut(Node<'t>)) {
    match node.kind() {
        "identifier" => push(node),
        "object_pattern" => {
            let mut cursor = node.walk();
            for item in node.named_children(&mut cursor) {
                match item.kind() {
                    "shorthand_property_identifier_pattern" => push(item),
                    "pair_pattern" => {
                        if let Some(value) = item.child_by_field_name("value") {
                            pattern(value, push);
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::parse::JsParser;

    fn names(path: &str, source: &str) -> (Vec<(String, u32)>, Option<u32>) {
        let mut parser = JsParser::new().expect("the grammars");
        let file = parser.read(path, source);
        (
            file.named.into_iter().map(|n| (n.name, n.line)).collect(),
            file.default_export,
        )
    }

    #[test]
    fn each_form_of_export() {
        let source = "export async function GET() {}\nexport function POST() {}\nexport const PUT = () => {};\nexport const { DELETE, PATCH: OPTIONS } = handler(auth);\nexport { handler as HEAD };\nexport { fallback } from \"./x\";\nexport * from \"./y\";\nexport default function () {}\nexport class Store {}\n";
        let (found, default) = names("app/api/route.ts", source);
        let found: Vec<&str> = found.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            found,
            [
                "GET", "POST", "PUT", "DELETE", "OPTIONS", "HEAD", "fallback", "Store"
            ]
        );
        assert_eq!(default, Some(8));
        assert_eq!(names("a.ts", "export * from './x';\n"), (Vec::new(), None));
    }
}
