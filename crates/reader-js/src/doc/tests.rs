use super::{Item, file_doc};

fn comment(text: &str, first_line: u32, end: usize) -> Item<'_> {
    let last_line = first_line + u32::try_from(text.matches('\n').count()).unwrap_or(0);
    Item::Comment {
        text,
        first_line,
        last_line,
        end,
    }
}

#[test]
fn the_comment_must_end_before_the_first_error() {
    let items = [comment("// Reads.", 1, 9), Item::Other { line: 3 }];
    assert_eq!(
        file_doc(&items, Some(20)).map(|doc| doc.text),
        Some("Reads.".to_owned())
    );
    assert_eq!(file_doc(&items, Some(5)), None);
}

#[test]
fn a_comment_for_a_tool_or_a_licence_is_skipped() {
    let items = [
        comment("/*! keep */", 1, 11),
        comment("/// <reference types=\"vite/client\" />", 2, 40),
        comment("// Copyright 2026 A person", 3, 60),
        comment("// @ts-check", 4, 70),
        Item::Other { line: 5 },
    ];
    assert_eq!(file_doc(&items, None), None);
}

#[test]
fn a_run_of_line_comments_stops_at_a_gap() {
    let items = [
        comment("// One.", 1, 7),
        comment("// Two.", 3, 20),
        Item::Other { line: 4 },
    ];
    assert_eq!(
        file_doc(&items, None).map(|doc| doc.text),
        Some("One.".to_owned())
    );
}
