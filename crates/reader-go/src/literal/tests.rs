use super::string_value;

#[test]
fn an_interpreted_literal_is_decoded_by_the_rules_of_go() {
    assert_eq!(string_value(r#""net/http""#).as_deref(), Some("net/http"));
    assert_eq!(string_value(r#""a\tb\"c\\""#).as_deref(), Some("a\tb\"c\\"));
    assert_eq!(
        string_value(r#""\x41\101é\U0001F600""#).as_deref(),
        Some("AAé😀")
    );
    assert_eq!(string_value(r#""é""#).as_deref(), Some("é"));
    assert_eq!(
        string_value(r#""\a\b\f\n\r\v""#).as_deref(),
        Some("\x07\x08\x0c\n\r\x0b")
    );
    assert_eq!(string_value(r#""""#).as_deref(), Some(""));
}

#[test]
fn a_raw_literal_keeps_its_text_without_carriage_returns() {
    assert_eq!(string_value("`a\\tb`").as_deref(), Some("a\\tb"));
    assert_eq!(string_value("`a\r\nb`").as_deref(), Some("a\nb"));
}

#[test]
fn a_literal_that_go_refuses_has_no_value() {
    for text in [
        r#""\q""#,
        r#""\x4""#,
        r#""\400""#,
        r#""\uD800""#,
        r#""\xff""#,
        r#""\'""#,
        r#""abc"#,
        "abc",
        "`abc",
        r#"""#,
    ] {
        assert_eq!(string_value(text), None, "{text}");
    }
}
