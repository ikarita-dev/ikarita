//! The JSON form of the map data (02c), and the example of 02e.

use crate::tests::example;

use super::ReadError;
use crate::map::{Map, NotLookedFor};

/// The JSON block of 02e, byte for byte: the expected bytes come from the
/// spec itself, so that the test and the spec cannot disagree.
fn spec_example() -> &'static str {
    let spec = include_str!("../../../../docs/spec/02e-map-data-example.md");
    let start = spec.find("```json\n").expect("02e has a JSON block") + "```json\n".len();
    let length = spec[start..].find("\n```\n").expect("the JSON block ends") + 1;
    &spec[start..start + length]
}

fn map_with_text(text: &str) -> Map {
    Map {
        format: crate::map::FORMAT,
        parts: Vec::new(),
        relations: Vec::new(),
        not_looked_for: vec![NotLookedFor {
            text: text.to_owned(),
            place: None,
        }],
        left_out: Vec::new(),
        not_read: Vec::new(),
    }
}

/// The written form of `text` as a string of the map data.
fn written(text: &str) -> String {
    let json = map_with_text(text).to_json();
    let line = json
        .lines()
        .find(|line| line.starts_with("      \"text\": "))
        .expect("the line of the text");
    let value = line.trim_start_matches("      \"text\": ");
    value.strip_suffix(',').expect("a key follows").to_owned()
}

#[test]
fn the_example_of_02e_is_written_byte_for_byte() {
    assert_eq!(example::map().to_json(), spec_example());
}

#[test]
fn the_example_of_02e_is_read_back_and_written_again() {
    let read = Map::from_json(spec_example()).expect("02e is valid map data");
    assert_eq!(read, example::map());
    assert_eq!(read.to_json(), spec_example());
}

#[test]
fn the_form_of_02c() {
    let expected = "{\n  \"format\": 10,\n  \"parts\": [],\n  \"relations\": [],\n  \"notLookedFor\": [\n    {\n      \"text\": \"SQL tables\",\n      \"place\": null\n    }\n  ],\n  \"leftOut\": [],\n  \"notRead\": []\n}\n";
    assert_eq!(map_with_text("SQL tables").to_json(), expected);
}

#[test]
fn the_document_ends_with_one_lf_and_has_no_cr() {
    let json = example::map().to_json();
    assert!(json.ends_with("}\n") && !json.ends_with("\n\n"));
    assert!(!json.contains('\r'));
    assert!(!json.starts_with('\u{feff}'));
}

#[test]
fn quote_and_backslash_are_escaped() {
    assert_eq!(written("a\"b"), r#""a\"b""#);
    assert_eq!(written("a\\b"), r#""a\\b""#);
}

#[test]
fn the_control_characters_with_a_short_form_take_it() {
    assert_eq!(written("a\nb"), r#""a\nb""#);
    assert_eq!(written("a\tb"), r#""a\tb""#);
    assert_eq!(written("a\rb"), r#""a\rb""#);
    assert_eq!(written("a\u{8}b"), r#""a\bb""#);
    assert_eq!(written("a\u{c}b"), r#""a\fb""#);
}

#[test]
fn the_other_control_characters_take_lowercase_hexadecimal() {
    assert_eq!(written("\u{0}"), r#""\u0000""#);
    assert_eq!(written("\u{1}"), r#""\u0001""#);
    assert_eq!(written("\u{b}"), r#""\u000b""#);
    assert_eq!(written("\u{1b}"), r#""\u001b""#);
    assert_eq!(written("\u{1f}"), r#""\u001f""#);
}

#[test]
fn each_other_character_is_written_as_it_is() {
    for text in [
        "a/b",
        "\u{7f}",
        "größe",
        "→",
        "\u{2028}\u{2029}",
        "🗺",
        "<a href='x'>&amp;</a>",
        " ",
    ] {
        assert_eq!(written(text), format!("\"{text}\""), "{text:?}");
    }
}

#[test]
fn each_escaped_text_is_read_back() {
    let all: String = (0u8..0x20).map(char::from).collect::<String>() + "\"\\/\u{7f}größe🗺";
    let json = map_with_text(&all).to_json();
    let read = Map::from_json(&json).expect("valid map data");
    assert_eq!(read, map_with_text(&all));
}

#[test]
fn a_missing_key_is_refused() {
    for key in [
        "\n      \"span\": null,",
        "\n      \"parent\": null,",
        ",\n      \"place\": null",
    ] {
        let json = spec_example().replacen(key, "", 1);
        assert_ne!(json, spec_example(), "{key:?}");
        assert!(
            matches!(Map::from_json(&json), Err(ReadError::Json(_))),
            "{key:?}"
        );
    }
    let json = spec_example().replacen(",\n          \"lastLine\": 2", "", 1);
    assert!(matches!(Map::from_json(&json), Err(ReadError::Json(_))));
}

#[test]
fn an_unknown_key_is_refused() {
    let json = spec_example().replacen(
        "\"format\": 10,",
        "\"format\": 10,\n  \"commit\": \"abc\",",
        1,
    );
    assert!(matches!(Map::from_json(&json), Err(ReadError::Json(_))));
}

#[test]
fn an_unknown_machine_value_is_refused() {
    let json = spec_example().replacen("\"role\": \"app\"", "\"role\": \"package\"", 1);
    assert!(matches!(Map::from_json(&json), Err(ReadError::Json(_))));
}

#[test]
fn a_number_with_a_sign_or_a_fraction_is_refused() {
    for number in ["-1", "1.0", "1e0"] {
        let json =
            spec_example().replacen("\"lastLine\": 2", &format!("\"lastLine\": {number}"), 1);
        assert!(
            matches!(Map::from_json(&json), Err(ReadError::Json(_))),
            "{number}"
        );
    }
}

#[test]
fn a_format_that_is_not_known_is_refused_with_a_clear_message() {
    let json = spec_example().replacen("\"format\": 10", "\"format\": 1", 1);
    let error = Map::from_json(&json).expect_err("format 1 is of an older version");
    assert_eq!(error, ReadError::UnknownFormat(1));
    assert_eq!(
        error.to_string(),
        "the map data has the format 1, and this version reads only the format 10"
    );
}

#[test]
fn a_format_of_a_later_shape_is_refused_before_its_shape_is_read() {
    let json = "{\"format\": 11, \"levels\": []}";
    assert_eq!(Map::from_json(json), Err(ReadError::UnknownFormat(11)));
}

#[test]
fn a_byte_order_mark_is_refused() {
    let json = format!("\u{feff}{}", spec_example());
    assert!(matches!(Map::from_json(&json), Err(ReadError::Json(_))));
}

#[test]
fn map_data_that_breaks_a_rule_of_the_model_is_refused() {
    let mut map = example::map();
    map.parts.swap(0, 1);
    let json = map.to_json();
    assert!(matches!(Map::from_json(&json), Err(ReadError::Invalid(_))));
}

#[test]
fn a_document_with_cr_lf_is_read_and_written_again_with_lf_only() {
    let crlf = spec_example().replace('\n', "\r\n");
    let read = Map::from_json(&crlf).expect("the reader is lenient on the line ends");
    assert_eq!(read, example::map());
    assert_eq!(read.to_json(), spec_example());
}
