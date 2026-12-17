use super::parse;
use ikarita_jsonc::{Node, ParseError, Value};

fn text(node: &Node) -> &str {
    match &node.value {
        Value::Text(text) => text,
        other => panic!("not a text: {other:?}"),
    }
}

fn list(node: &Node) -> &[Node] {
    match &node.value {
        Value::List(items) => items,
        other => panic!("not a list: {other:?}"),
    }
}

const FILE: &str = "name = \"shop-api\"\n\
\n\
[[d1_databases]]\n\
binding = \"DB\"\n\
database_name = \"shop\"\n\
\n\
[queues]\n\
producers = [{ binding = \"ORDERS\", queue = \"orders\" }]\n\
[env.staging]\n\
vars = { A = 1 }\n\
\n\
[[env.staging.d1_databases]]\n\
binding = \"DB\"\n\
\n\
[[env.prod.r2_buckets]]\n\
binding = \"FILES\"\n";

#[test]
fn each_key_has_its_line_in_each_form() {
    let top = parse(FILE).expect("valid TOML");
    let name = top.member("name").expect("name");
    assert_eq!((name.line, text(&name.node)), (1, "shop-api"));
    let d1 = top.member("d1_databases").expect("d1");
    let entries = list(&d1.node);
    assert_eq!(entries[0].line, 3);
    let binding = entries[0].member("binding").expect("binding");
    assert_eq!((binding.line, text(&binding.node)), (4, "DB"));
    let queues = top.member("queues").expect("queues");
    assert_eq!(queues.line, 7);
    let producers = queues.node.member("producers").expect("producers");
    assert_eq!(producers.line, 8);
    let producer = &list(&producers.node)[0];
    assert_eq!(producer.member("binding").map(|m| m.line), Some(8));
    let env = top.member("env").expect("env");
    let staging = env.node.member("staging").expect("staging");
    assert_eq!(staging.node.member("vars").map(|m| m.line), Some(10));
    let staged = staging.node.member("d1_databases").expect("staged");
    let entry = &list(&staged.node)[0];
    assert_eq!(entry.member("binding").map(|m| m.line), Some(13));
    let prod = env.node.member("prod").expect("prod");
    let bucket = &list(&prod.node.member("r2_buckets").expect("r2").node)[0];
    assert_eq!(bucket.member("binding").map(|m| m.line), Some(16));
}

#[test]
fn a_number_is_not_a_text() {
    let top = parse("[[d1_databases]]\nbinding = 7\n").expect("valid TOML");
    let entry = &list(&top.member("d1_databases").expect("d1").node)[0];
    assert_eq!(
        entry.member("binding").expect("binding").node.value,
        Value::Other
    );
}

#[test]
fn a_refused_file_gives_the_line_of_the_parser() {
    assert_eq!(
        parse("name = \"a\"\n\nbinding = = 3\n"),
        Err(ParseError { line: Some(3) })
    );
    // Two equal keys are a parse error in TOML (06a).
    assert!(parse("name = \"a\"\nname = \"b\"\n").is_err());
}

#[test]
fn a_deep_nesting_is_a_parse_error_and_not_a_crash() {
    let deep = format!("a = {}1{}\n", "[".repeat(100_000), "]".repeat(100_000));
    assert!(parse(&deep).is_err());
    let tables = format!("a = {}{}\n", "{ b = ".repeat(100_000), "}".repeat(100_000));
    assert!(parse(&tables).is_err());
}
