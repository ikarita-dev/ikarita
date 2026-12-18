use super::{Missing, parts_have};

fn missing(line: Option<u32>) -> Missing {
    Missing {
        word: "module".to_owned(),
        label: "shop::refunds".to_owned(),
        path: "src/refunds.rs".to_owned(),
        line,
        rule: "write a //! comment at the top of the file.".to_owned(),
    }
}

#[test]
fn a_line_names_the_part_its_place_and_its_rule() {
    assert_eq!(
        missing(None).line_text(),
        "module shop::refunds (src/refunds.rs): write a //! comment at the top of the file."
    );
    assert!(
        missing(Some(12))
            .line_text()
            .contains("(src/refunds.rs:12)")
    );
}

#[test]
fn the_count_agrees_with_its_verb() {
    assert_eq!(parts_have(1), "1 changed part has");
    assert_eq!(parts_have(3), "3 changed parts have");
}
