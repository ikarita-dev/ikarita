use super::Custom;
use crate::parse::JsParser;

fn description(template: &str, source: &str) -> Option<String> {
    let custom = Custom::new(template).expect("a template");
    let file = JsParser::new().expect("grammars").read("a.ts", source);
    let text = file.doc.expect("a file comment").text;
    Some(custom.strip(&text).unwrap_or(text))
}

#[test]
fn the_fixed_text_of_a_block_template_is_removed() {
    let template = "/**\n * Summary: {description}\n * Team: web\n */";
    let source = "/**\n * Summary: Request-scoped session accessors\n * for the server.\n * Team: web\n */\n\nexport const a = 1;\n";
    assert_eq!(
        description(template, source).as_deref(),
        Some("Request-scoped session accessors\nfor the server.")
    );
}

#[test]
fn the_fixed_text_of_a_line_template_is_removed() {
    let template = "// Team: web\n// {description} (owned)";
    let source = "// Team: web\n// Keeps the prices. (owned)\n\nexport const a = 1;\n";
    assert_eq!(
        description(template, source).as_deref(),
        Some("Keeps the prices.")
    );
}

#[test]
fn a_comment_that_does_not_match_is_read_as_before() {
    let template = "/**\n * Summary: {description}\n * Team: web\n */";
    let source = "// Keeps the prices.\n\nexport const a = 1;\n";
    assert_eq!(
        description(template, source).as_deref(),
        Some("Keeps the prices.")
    );
    let source = "/**\n * Summary: Keeps.\n * Team: data\n */\n\nexport const a = 1;\n";
    assert_eq!(
        description(template, source).as_deref(),
        Some("Summary: Keeps.\nTeam: data")
    );
}

#[test]
fn a_template_where_the_reader_cannot_find_the_place_is_refused() {
    assert_eq!(
        Custom::new("/**\n * @author A\n * {description}\n */"),
        None
    );
    assert!(Custom::new("/** @file {description} */").is_some());
    assert_eq!(Custom::new("// no place"), None);
}
