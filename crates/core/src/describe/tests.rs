//! The descriptions (07a, "The descriptions"; 02b).

use ikarita_model::{Description, Place, Text};

use super::{description, uniform};
use crate::tests::kinds::{CRATE, D1, MODULE};
use crate::tests::part;

fn text(text: &str, path: &str, line: u32, last_line: u32) -> Text {
    Text {
        text: text.to_owned(),
        place: Place::line(path, line),
        last_line,
    }
}

fn uniform_text(raw: &str) -> Option<String> {
    uniform(&text(raw, "src/lib.rs", 1, 9)).map(|text| text.text)
}

#[test]
fn the_text_is_made_uniform() {
    assert_eq!(uniform_text("a\r\nb\rc\n").as_deref(), Some("a\nb\nc"));
    assert_eq!(uniform_text("a  \nb\t\n").as_deref(), Some("a\nb"));
    assert_eq!(
        uniform_text("\n  \n\nFirst.\n\n  Second.  \n\n \n").as_deref(),
        Some("First.\n\n  Second.")
    );
    assert_eq!(uniform_text(""), None);
    assert_eq!(uniform_text(" \r\n \n"), None);
}

#[test]
fn the_place_and_the_last_line_stay_as_the_reader_gave_them() {
    let made = uniform(&text("\nA.\n", "src/a.rs", 3, 7)).expect("a text");
    assert_eq!(made.place, Place::line("src/a.rs", 3));
    assert_eq!(made.last_line, 7);
}

#[test]
fn the_summary_is_the_manifest_description_first() {
    let mut crate_part = part("crate:a", &CRATE, "Cargo.toml");
    crate_part.doc_comment = Some(text("The doc. More.", "src/lib.rs", 1, 1));
    crate_part.manifest_description = Some(text("From Cargo  ", "Cargo.toml", 4, 4));
    assert_eq!(
        description(&crate_part),
        Some(Description {
            summary: "From Cargo".to_owned(),
            description_file: None,
            doc_comment: Some(text("The doc. More.", "src/lib.rs", 1, 1)),
            manifest_description: Some(text("From Cargo", "Cargo.toml", 4, 4)),
        })
    );
}

#[test]
fn else_the_summary_is_the_first_sentence_of_the_doc_comment() {
    let mut module = part("module:a::b", &MODULE, "src/b.rs");
    module.doc_comment = Some(text("# B\n\nThe b module. It works.\r\n", "src/b.rs", 1, 4));
    assert_eq!(
        description(&module),
        Some(Description {
            summary: "The b module.".to_owned(),
            description_file: None,
            doc_comment: Some(text("# B\n\nThe b module. It works.", "src/b.rs", 1, 4)),
            manifest_description: None,
        })
    );
}

#[test]
fn a_doc_comment_with_no_paragraph_text_is_null() {
    let mut module = part("module:a::b", &MODULE, "src/b.rs");
    module.doc_comment = Some(text("```\ncode\n```", "src/b.rs", 1, 3));
    assert_eq!(description(&module), None);
    module.manifest_description = None;
    module.doc_comment = Some(text("  \n", "src/b.rs", 1, 1));
    assert_eq!(description(&module), None);

    let mut crate_part = part("crate:a", &CRATE, "Cargo.toml");
    crate_part.doc_comment = Some(text("```\ncode\n```", "src/lib.rs", 1, 3));
    crate_part.manifest_description = Some(text("Cargo text", "Cargo.toml", 4, 4));
    let made = description(&crate_part).expect("a description");
    assert_eq!(made.doc_comment, None);
    assert_eq!(made.summary, "Cargo text");
}

#[test]
fn no_text_is_no_description() {
    assert_eq!(description(&part("crate:a", &CRATE, "Cargo.toml")), None);
}

#[test]
fn a_data_store_always_has_no_description() {
    let mut store = part("d1:db", &D1, "wrangler.toml");
    store.doc_comment = Some(text("A text.", "wrangler.toml", 1, 1));
    assert_eq!(description(&store), None);
}

#[test]
fn an_empty_first_sentence_makes_the_doc_comment_null() {
    for raw in ["#", "# ", "![](logo.svg)", "[](x)"] {
        let mut module = part("module:a::b", &MODULE, "src/b.rs");
        module.doc_comment = Some(text(raw, "src/b.rs", 1, 1));
        assert_eq!(description(&module), None, "{raw:?}");
    }
}

#[test]
fn a_doc_comment_that_starts_with_a_list_stays() {
    let mut module = part("module:a::b", &MODULE, "src/b.rs");
    module.doc_comment = Some(text("- Reads the file. Then.\n- Writes.", "src/b.rs", 1, 2));
    let made = description(&module).expect("a description");
    assert_eq!(made.summary, "Reads the file.");
    assert_eq!(
        made.doc_comment.map(|t| t.text).as_deref(),
        Some("- Reads the file. Then.\n- Writes.")
    );
}
