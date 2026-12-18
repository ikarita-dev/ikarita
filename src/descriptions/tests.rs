use super::{Missing, count_and_command, more_parts, parts_have};

fn missing(line: Option<u32>) -> Missing {
    Missing {
        word: "module".to_owned(),
        label: "shop::refunds".to_owned(),
        path: "src/refunds.rs".to_owned(),
        line,
        rule: "Write a //! comment at the top of the file.".to_owned(),
    }
}

#[test]
fn a_line_names_the_part_its_place_and_its_rule() {
    assert_eq!(
        missing(None).line_text(),
        "src/refunds.rs. Write a //! comment at the top of the file."
    );
    assert!(
        missing(Some(12))
            .line_text()
            .starts_with("src/refunds.rs:12. ")
    );
}

#[test]
fn the_count_agrees_with_its_verb() {
    assert_eq!(parts_have(1), "1 changed part has");
    assert_eq!(parts_have(3), "3 changed parts have");
}

#[test]
fn the_line_before_a_template_counts_and_names_one_command() {
    assert_eq!(
        count_and_command(1),
        "1 changed part has no description. To let agents write it, run: ikarita template"
    );
    assert_eq!(
        count_and_command(2),
        "2 changed parts have no description. To let agents write them, run: ikarita template"
    );
    assert!(count_and_command(1).len() < 100 - "ikarita: ".len());
}

#[test]
fn the_line_of_the_other_parts_agrees_with_its_count() {
    assert_eq!(
        more_parts(1),
        "no description: 1 more part; see \"Descriptions\" in docs/ikarita/README.md."
    );
    assert_eq!(
        more_parts(2),
        "no description: 2 more parts; see \"Descriptions\" in docs/ikarita/README.md."
    );
}
