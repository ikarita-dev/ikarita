use super::{DEPTH, parse};
use crate::tree::{Node, ParseError, Value};

fn text(node: &Node) -> &str {
    match &node.value {
        Value::Text(text) => text,
        other => panic!("not a text: {other:?}"),
    }
}

const FILE: &str = "// The Worker.\r\n\
{\r\n\
  \"name\": \"shop-jobs\", /* the name */\r\n\
  \"d1_databases\": [\r\n\
    {\r\n\
      \"binding\": \"SHOP_DB\",\r\n\
      \"database_name\": \"shop-production\",\r\n\
    },\r\n\
  ],\r\n\
  \"kv_namespaces\": [{ \"binding\": \"CACHE\", \"id\": \"0f2c9a\" }],\r\n\
  \"other\": [1, -2.5e+3, true, false, null, {}, []],\r\n\
}\r\n";

#[test]
fn comments_trailing_commas_and_cr_lf_lines() {
    let top = parse(FILE).expect("valid JSONC");
    assert_eq!(top.line, 2);
    let name = top.member("name").expect("name");
    assert_eq!((name.line, text(&name.node)), (3, "shop-jobs"));
    let Value::List(entries) = &top.member("d1_databases").expect("d1").node.value else {
        panic!("a list");
    };
    assert_eq!(entries[0].line, 5);
    let binding = entries[0].member("binding").expect("binding");
    assert_eq!((binding.line, text(&binding.node)), (6, "SHOP_DB"));
    let kv = top.member("kv_namespaces").expect("kv");
    assert_eq!(kv.line, 10);
}

#[test]
fn the_last_of_two_equal_keys_wins() {
    let top = parse("{\n\"a\": \"1\",\n\"b\": \"2\",\n\"a\": \"3\"\n}").expect("valid");
    let members = top.members().expect("a table");
    assert_eq!(members.len(), 2);
    let a = top.member("a").expect("a");
    assert_eq!((a.line, text(&a.node)), (4, "3"));
}

#[test]
fn escapes_are_decoded() {
    let top = parse(r#"{"a": "x\"\\\/\b\f\n\r\t\u00e9\ud83d\ude00\ud800y"}"#).expect("valid");
    assert_eq!(
        text(&top.member("a").expect("a").node),
        "x\"\\/\u{8}\u{c}\n\r\té😀\u{fffd}y"
    );
}

#[test]
fn each_extension_other_than_comments_and_trailing_commas_is_refused() {
    let refused = [
        "{'a': 1}",
        "{a: 1}",
        "[1,,]",
        "[,]",
        "{,}",
        "[01]",
        "[1.]",
        "[.5]",
        "[+1]",
        "[0x10]",
        "[NaN]",
        "[\"a\nb\"]",
        "[\"\\x\"]",
        "[1] [2]",
        "/* open",
        "[1 2]",
        "{\"a\" 1}",
        "",
        "# a comment\n{}",
    ];
    for text in refused {
        assert!(parse(text).is_err(), "{text:?} must be refused");
    }
}

#[test]
fn an_error_has_the_line_of_the_parser() {
    assert_eq!(
        parse("{\n  \"a\": 1,\n  \"b\": ?\n}"),
        Err(ParseError { line: Some(3) })
    );
    assert_eq!(parse("{\n/* not closed"), Err(ParseError { line: Some(2) }));
}

#[test]
fn a_deep_nesting_is_a_parse_error_and_not_a_crash() {
    let deep = format!("{}{}", "[".repeat(1_000_000), "]".repeat(1_000_000));
    assert!(parse(&deep).is_err());
    let objects = format!("{}1{}", "{\"a\":".repeat(100_000), "}".repeat(100_000));
    assert!(parse(&objects).is_err());
    let limit = format!("{}{}", "[".repeat(DEPTH), "]".repeat(DEPTH));
    assert!(parse(&limit).is_ok());
    let over = format!("{}{}", "[".repeat(DEPTH + 1), "]".repeat(DEPTH + 1));
    assert!(parse(&over).is_err());
}

#[test]
fn a_large_flat_file_is_parsed() {
    let items = vec!["{\"binding\": \"B\", \"id\": \"x\"}"; 200_000].join(",");
    let top = parse(&format!("{{\"kv_namespaces\": [{items}]}}")).expect("valid");
    let Value::List(entries) = &top.member("kv_namespaces").expect("kv").node.value else {
        panic!("a list");
    };
    assert_eq!(entries.len(), 200_000);
}

#[test]
fn a_key_needs_a_value_and_each_position_of_the_grammar_is_checked() {
    let refused = [
        "{\"a\":}",
        "{\"a\": }",
        "{\"a\":\n// c\n}",
        "{\"a\":1,\"b\":}",
        "{\"a\":1,\"b\": /* c */ }",
        "[{\"a\":}]",
        "{\"d1_databases\":[{\"binding\":\"DB\",\"database_name\":}]}",
        "[1,,]",
        "{,}",
        "{\"a\" 1}",
        "{\"a\"}",
        "[1 2]",
        "{\"a\":1,,\"b\":2}",
        "{\"a\":1 \"b\":2}",
        ",",
        "[,]",
        "{\"a\":1}]",
        "[1}",
        "{\"a\":",
        "{\"a\":\"text",
        "{\"a\":[1,",
        "{\"a\":tru",
        "{\"a\":-",
        "{\"a\":1",
        "{\"a\"",
        "[",
    ];
    for text in refused {
        assert!(parse(text).is_err(), "{text:?} must be refused");
    }
    let accepted = [
        "{}",
        "[]",
        "{ }",
        "[ ]",
        "{\"a\":1,}",
        "[1,]",
        "{\"a\":{},\"b\":[],}",
    ];
    for text in accepted {
        assert!(parse(text).is_ok(), "{text:?} must be accepted");
    }
}

#[test]
fn a_lone_surrogate_becomes_the_replacement_character() {
    let top = parse(r#"{"a": "\ud800", "b": "\udc00x", "c": "\ud800A"}"#).expect("valid");
    assert_eq!(text(&top.member("a").expect("a").node), "\u{fffd}");
    assert_eq!(text(&top.member("b").expect("b").node), "\u{fffd}x");
    assert_eq!(text(&top.member("c").expect("c").node), "\u{fffd}A");
}

#[test]
fn many_keys_and_many_equal_keys_are_parsed() {
    let keys: Vec<String> = (0..100_000).map(|n| format!("\"k{n}\": {n}")).collect();
    let equal = vec!["\"k\": 1"; 100_000].join(",");
    let top = parse(&format!("{{{}, {equal}}}", keys.join(","))).expect("valid");
    assert_eq!(top.members().map(<[_]>::len), Some(100_001));
}

#[test]
fn the_comments_are_outside_the_strings() {
    let text = "// a\n{ \"b\": \"// no \\\" /* no */\", /* c */ \"d\": 1 } // e";
    let found = super::comments(text).expect("a parse");
    let found: Vec<&str> = found.into_iter().map(|range| &text[range]).collect();
    assert_eq!(found, ["// a", "/* c */", "// e"]);
    assert_eq!(super::comments("{ // a"), None);
}
