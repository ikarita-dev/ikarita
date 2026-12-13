use super::*;

fn value(text: &str, block: bool, first_line: u32, last_line: u32) -> DocValue {
    DocValue {
        text: text.to_owned(),
        block,
        first_line,
        last_line,
    }
}

fn text_of(values: &[DocValue]) -> Option<String> {
    text("src/lib.rs", values).map(|text| text.text)
}

#[test]
fn line_comments_lose_their_common_indent_and_blank_ends() {
    let values = [
        value("", false, 3, 3),
        value(" The shop.", false, 4, 4),
        value("", false, 5, 5),
        value("     indented code", false, 6, 6),
        value(" Last.   ", false, 7, 7),
        value(" ", false, 8, 8),
    ];
    let made = text("src/lib.rs", &values);
    assert_eq!(
        made,
        Some(Text {
            text: "The shop.\n\n    indented code\nLast.".to_owned(),
            place: Place::line("src/lib.rs", 3),
            last_line: 8,
        })
    );
}

#[test]
fn a_block_comment_with_stars_loses_them() {
    let values = [value("\n * First line.\n *\n *   Deeper.\n ", true, 1, 5)];
    assert_eq!(
        text_of(&values),
        Some("First line.\n\n  Deeper.".to_owned())
    );
}

#[test]
fn a_block_comment_without_stars_on_each_line_keeps_them() {
    let values = [value("\n  * One.\n  Two *.\n", true, 1, 4)];
    assert_eq!(text_of(&values), Some("* One.\nTwo *.".to_owned()));
}

#[test]
fn an_empty_text_is_no_description() {
    assert_eq!(
        text_of(&[value("  ", false, 1, 1), value("", false, 2, 2)]),
        None
    );
    assert_eq!(text_of(&[]), None);
}

#[test]
fn a_tab_counts_as_one_character_of_indent() {
    let values = [value("\tOne.", false, 1, 1), value("\t\tTwo.", false, 2, 2)];
    assert_eq!(text_of(&values), Some("One.\n\tTwo.".to_owned()));
}

#[test]
fn a_module_takes_its_inner_doc_before_its_outer_doc() {
    let file =
        syn::parse_file("/// Outer.\nmod a {\n    //! Inner.\n}\n/// Only outer.\nmod b {}\n")
            .unwrap();
    let modules: Vec<syn::ItemMod> = file
        .items
        .into_iter()
        .filter_map(|item| match item {
            syn::Item::Mod(item) => Some(item),
            _ => None,
        })
        .collect();
    let docs = |at: usize, inner: bool| crate::attrs::doc_values(&modules[at].attrs, inner);
    let (a_inner, a_outer) = (docs(0, true), docs(0, false));
    let a = module_description(("src/lib.rs", &a_inner), ("src/lib.rs", &a_outer));
    assert_eq!(
        a.map(|text| (text.text, text.place.line)),
        Some(("Inner.".to_owned(), Some(3)))
    );
    let (b_inner, b_outer) = (docs(1, true), docs(1, false));
    let b = module_description(("src/lib.rs", &b_inner), ("src/lib.rs", &b_outer));
    assert_eq!(
        b.map(|text| (text.text, text.place.line)),
        Some(("Only outer.".to_owned(), Some(5)))
    );
}
