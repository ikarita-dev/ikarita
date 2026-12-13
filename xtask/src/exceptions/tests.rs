use super::parse;

#[test]
fn an_empty_file_has_no_exception() {
    assert!(parse("").expect("parses").is_empty());
    assert!(
        parse("# Only comments.\n\n   # More.\n")
            .expect("parses")
            .is_empty()
    );
}

#[test]
fn a_line_gives_the_path() {
    let list =
        parse("\"src/a.rs\" = \"One table.\"\n\"src/\\\"b\\\"\\\\.rs\" = \"Say \\\"why\\\".\"\n")
            .expect("parses");
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].path, "src/a.rs");
    assert_eq!(list[1].path, "src/\"b\"\\.rs");
}

#[test]
fn a_line_that_is_not_a_path_and_a_reason_is_an_error() {
    for text in [
        "src/a.rs = \"A reason.\"\n",
        "\"src/a.rs\" \"A reason.\"\n",
        "\"src/a.rs\" = 3\n",
        "\"src/a.rs\" = \"A reason.\" extra\n",
        "\"src/a.rs = \"A reason.\"\n",
        "[files]\n",
        "\"src/a.rs\" = \"bad \\n escape\"\n",
    ] {
        let error = parse(text).expect_err(text);
        assert!(error.to_string().contains("line 1"), "{error}");
    }
}

#[test]
fn an_empty_path_or_reason_is_an_error() {
    assert!(parse("\"\" = \"A reason.\"\n").is_err());
    assert!(parse("\"src/a.rs\" = \"\"\n").is_err());
    assert!(parse("\"src/a.rs\" = \"   \"\n").is_err());
}

#[test]
fn a_path_listed_two_times_is_an_error() {
    let error = parse("\"src/a.rs\" = \"One.\"\n\"src/a.rs\" = \"Two.\"\n").expect_err("two times");
    assert!(error.to_string().contains("line 2"), "{error}");
}
