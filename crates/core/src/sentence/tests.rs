//! The first sentence of a doc comment (02b, "The first sentence").

use super::{first_sentence, remove_link_targets};

fn first(text: &str) -> Option<String> {
    first_sentence(text)
}

fn is(text: &str, sentence: &str) {
    assert_eq!(first(text).as_deref(), Some(sentence), "for {text:?}");
}

#[test]
fn the_examples_of_02b() {
    is("The public API. It checks the caller.", "The public API.");
    is(
        "Calls e.g. the supplier. Then stops.",
        "Calls e.g. the supplier.",
    );
    is("Wraps `fs.read`. Then stops.", "Wraps `fs.read`.");
    is(
        "# Shop API\n\nAnswers each request.",
        "Answers each request.",
    );
    is(
        "\nReads the [list](https://x.example/a.b). Then...",
        "Reads the list.",
    );
    is("Version 1.5 of the format", "Version 1.5 of the format");
}

#[test]
fn the_paragraph_ends_at_an_empty_line_a_code_block_a_heading_or_a_list() {
    is("First line\nsecond line\n\nNext.", "First line second line");
    is("Line one\n```\ncode\n```", "Line one");
    is("Line one\n~~~\ncode\n~~~", "Line one");
    is("Line one\n# Heading", "Line one");
    is("Line one\n- item", "Line one");
    is("Line one\n* item", "Line one");
    is("Line one\n+ item", "Line one");
    is("Line one\n12. item", "Line one");
    is("Line one\n12.5 more", "Line one 12.5 more");
}

#[test]
fn each_line_is_trimmed_and_joined_with_one_space() {
    is("  The   start\n   of the text  ", "The   start of the text");
}

#[test]
fn a_code_block_at_the_start_is_skipped() {
    is("```\nlet a = 1;\n```\n\nAfter the code.", "After the code.");
    is(
        "# Title\n```rust\nx\n```\n# Two\n\nText here.",
        "Text here.",
    );
}

#[test]
fn only_headings_give_the_text_of_the_first_heading() {
    is("# Shop API\n\n## Second", "Shop API");
    is("### Deep  ", "Deep");
}

#[test]
fn no_paragraph_text_is_null() {
    assert_eq!(first(""), None);
    assert_eq!(first("\n\n"), None);
    assert_eq!(first("```\ncode only\n```"), None);
}

#[test]
fn an_empty_first_sentence_is_null() {
    assert_eq!(first("#"), None);
    assert_eq!(first("# "), None);
    assert_eq!(first("![](logo.svg)"), None);
    assert_eq!(first("[](x)"), None);
    assert_eq!(first("![](logo.svg)\n\nMore text."), None);
}

#[test]
fn a_list_as_the_first_block_gives_the_text_of_its_first_item() {
    is("- a list first", "a list first");
    is("# Title\n\n* First item. More.\n* Second.", "First item.");
    is("1. One\n   two lines\n2. Next", "One two lines");
    is("  + [Link](x) item", "Link item");
}

#[test]
fn nested_brackets_and_parentheses_of_links() {
    assert_eq!(remove_link_targets("[![b](i.svg)](l)"), "b");
    assert_eq!(remove_link_targets("[a](https://x/(b)) c"), "a c");
    assert_eq!(remove_link_targets("[a [b] c](t) d"), "a [b] c d");
    is(
        "See [![badge](i.svg)](https://x.example/(a)). Then",
        "See badge.",
    );
}

#[test]
fn the_end_of_a_sentence() {
    is("Is it ready? Yes.", "Is it ready?");
    is("Stop! Now.", "Stop!");
    is("It ends here.", "It ends here.");
    is("Not here. but here. Then", "Not here. but here.");
    is("A (short) text.) More", "A (short) text.)");
    is("He said \"stop.\" Then", "He said \"stop.\"");
    is("Ends.\tTab is not a space", "Ends.\tTab is not a space");
    is("Uses `a. B` here. Then", "Uses `a. B` here.");
}

#[test]
fn one_letter_and_the_abbreviations_do_not_end_a_sentence() {
    is("Plan A. Then more. End", "Plan A. Then more.");
    is("Step 1. Next", "Step 1.");
    for word in [
        "e.g", "i.e", "etc", "vs", "cf", "approx", "incl", "no", "fig", "mr", "mrs", "dr", "st",
    ] {
        is(
            &format!("See {word}. Next. More"),
            &format!("See {word}. Next."),
        );
    }
    is("See Fig. Two. More", "See Fig. Two.");
    is("See (etc. More) now. X", "See (etc. More) now.");
}

#[test]
fn the_link_targets_are_removed() {
    assert_eq!(remove_link_targets("a [b](c) d"), "a b d");
    assert_eq!(remove_link_targets("a [b][ref] d"), "a b d");
    assert_eq!(remove_link_targets("a ![alt](img.png) d"), "a alt d");
    assert_eq!(
        remove_link_targets("see <https://x.example/a>"),
        "see https://x.example/a"
    );
    assert_eq!(remove_link_targets("a [`Name`] b"), "a `Name` b");
    assert_eq!(remove_link_targets("a [Name] b"), "a [Name] b");
    assert_eq!(remove_link_targets("a < b > c"), "a < b > c");
    assert_eq!(remove_link_targets("`[x](y)` z"), "`[x](y)` z");
    assert_eq!(remove_link_targets("a [b c"), "a [b c");
    assert_eq!(
        remove_link_targets("*emphasis* and `code`"),
        "*emphasis* and `code`"
    );
}
