//! The environment variables that a Go file reads with a fixed name (21a,
//! "VariableFact"): `os.Getenv` and `os.LookupEnv` with a string literal,
//! through the name of the import of `"os"`. The name, never its value.

use tree_sitter::{Node, Tree};

use crate::literal::string_value;
use crate::parse::line_of;

/// One read: the name, or `None` when it is not a string literal.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct GoVariable {
    pub name: Option<String>,
    pub line: u32,
}

/// The reads of variables of a tree, in the order of the file.
pub(crate) fn variables(tree: &Tree, source: &str) -> Vec<GoVariable> {
    let names = crate::patterns::local_names(tree, source, |path| path == "os");
    let mut found = Vec::new();
    if names.is_empty() {
        return found;
    }
    let text = |node: Node<'_>| node.utf8_text(source.as_bytes()).unwrap_or_default();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.kind() == "call_expression"
            && let Some(function) = node.child_by_field_name("function")
            && function.kind() == "selector_expression"
            && function
                .child_by_field_name("operand")
                .is_some_and(|operand| names.iter().any(|name| name == text(operand)))
            && function
                .child_by_field_name("field")
                .is_some_and(|field| matches!(text(field), "Getenv" | "LookupEnv"))
        {
            let first = node
                .child_by_field_name("arguments")
                .and_then(|arguments| arguments.named_child(0));
            found.push(GoVariable {
                name: first.and_then(|arg| string_value(text(arg))),
                line: line_of(node.start_position().row),
            });
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return found;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::parse::GoParser;

    fn reads(source: &str) -> Vec<(Option<String>, u32)> {
        let file = GoParser::new().unwrap().parse(source.as_bytes()).unwrap();
        file.variables
            .into_iter()
            .map(|v| (v.name, v.line))
            .collect()
    }

    #[test]
    fn getenv_and_lookupenv_through_the_name_of_the_import() {
        let source = "package a\n\nimport (\n\tsys \"os\"\n)\n\nfunc f(name string) {\n\t_ = sys.Getenv(\"A\")\n\t_, _ = sys.LookupEnv(`B`)\n\t_ = sys.Getenv(name)\n\t_ = os.Getenv(\"NOT_THE_IMPORT\")\n}\n";
        assert_eq!(
            reads(source),
            [
                (Some("A".to_owned()), 8),
                (Some("B".to_owned()), 9),
                (None, 10)
            ]
        );
    }

    #[test]
    fn a_file_with_no_import_of_os_reads_no_variable() {
        assert!(reads("package a\n\nfunc f() { _ = os.Getenv(\"A\") }\n").is_empty());
    }
}
