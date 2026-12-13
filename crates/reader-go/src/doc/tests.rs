use super::{Comment, FileDoc, file_doc};

fn line(first_line: u32, text: &str) -> Comment<'_> {
    Comment {
        first_line,
        last_line: first_line,
        text,
    }
}

fn doc(text: &str, first_line: u32, last_line: u32) -> Option<FileDoc> {
    Some(FileDoc {
        text: text.to_owned(),
        first_line,
        last_line,
    })
}

#[test]
fn a_package_line_stays_as_written() {
    let comments = [line(1, "// Package sync copies the list.")];
    assert_eq!(
        file_doc(&comments, 2),
        doc("Package sync copies the list.", 1, 1)
    );
}

#[test]
fn a_blank_line_before_the_package_clause_means_no_doc_comment() {
    let comments = [line(1, "// Not the doc comment.")];
    assert_eq!(file_doc(&comments, 3), None);
    assert_eq!(file_doc(&[], 1), None);
}

#[test]
fn a_build_line_then_a_blank_line_is_not_part_of_it() {
    let comments = [line(1, "//go:build linux"), line(3, "// Package a b.")];
    assert_eq!(file_doc(&comments, 4), doc("Package a b.", 3, 3));
}

#[test]
fn a_directive_in_the_group_is_dropped_and_the_place_is_the_first_line_with_text() {
    let comments = [line(1, "//go:build linux"), line(2, "// Package a b.")];
    assert_eq!(file_doc(&comments, 3), doc("Package a b.", 2, 2));
    let comments = [line(1, "//"), line(2, "// Package a b.")];
    assert_eq!(file_doc(&comments, 3), doc("Package a b.", 2, 2));
}

#[test]
fn directives_and_empty_lines_follow_the_rules_of_go() {
    let comments = [
        line(1, "// First."),
        line(2, "//"),
        line(3, "//go:generate stringer -type=Kind"),
        line(4, "//"),
        line(5, "//\tIndented.   "),
        line(6, "//nolint:all"),
        line(7, "//line x.go:3"),
        line(8, "//export Name"),
        line(9, "//extern name"),
        line(10, "//"),
        line(11, "//Go:Build is text"),
    ];
    assert_eq!(
        file_doc(&comments, 12),
        doc("First.\n\n\tIndented.\n\nGo:Build is text", 1, 11)
    );
}

#[test]
fn the_last_line_ignores_a_directive_or_an_empty_line_at_the_end() {
    let comments = [line(1, "// Text."), line(2, "//"), line(3, "//go:embed x")];
    assert_eq!(file_doc(&comments, 4), doc("Text.", 1, 1));
}

#[test]
fn a_block_comment_is_split_at_each_line_end() {
    let comments = [Comment {
        first_line: 2,
        last_line: 7,
        text: "/*\n   Package labels prints.  \n\n\n   One line.\r\n*/",
    }];
    assert_eq!(
        file_doc(&comments, 8),
        doc("   Package labels prints.\n\n   One line.", 3, 6)
    );
}

#[test]
fn only_the_group_next_to_the_clause_counts() {
    let comments = [
        line(1, "// Licence text."),
        line(3, "// Package a is here."),
        Comment {
            first_line: 4,
            last_line: 5,
            text: "/* more\n*/",
        },
    ];
    assert_eq!(
        file_doc(&comments, 6),
        doc("Package a is here.\n more", 3, 4)
    );
}

#[test]
fn an_empty_text_is_no_doc_comment() {
    let comments = [line(1, "//go:build linux"), line(2, "//")];
    assert_eq!(file_doc(&comments, 3), None);
    let comments = [line(1, "/**/")];
    assert_eq!(file_doc(&comments, 2), None);
}
