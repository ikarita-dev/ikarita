//! The position text (10a, 12f): each step, each reason, and the
//! canonical text of the examples of 12f.

use super::{Position, encode};

fn reason(text: &str) -> String {
    let error = Position::parse(text).expect_err("a bad position");
    assert_eq!(error.code, "bad-position");
    error.message
}

#[test]
fn each_reason_of_the_steps_1_to_3() {
    assert_eq!(
        reason("view"),
        "the position 'view' is not valid: the item 'view' has no '='."
    );
    assert_eq!(
        reason("k=1"),
        "the position 'k=1' is not valid: 'k' is not a key of a position (view, open, sel, commit, follow)."
    );
    assert_eq!(
        reason("sel=a&sel=b"),
        "the position 'sel=a&sel=b' is not valid: the key 'sel' is two times."
    );
    assert_eq!(
        reason("sel=%FF"),
        "the position 'sel=%FF' is not valid: the value of sel is not valid UTF-8."
    );
    assert_eq!(
        reason("view=tree"),
        "the position 'view=tree' is not valid: 'tree' is not a view (structure, change, impact)."
    );
    assert_eq!(
        reason("view=impact&"),
        "the position 'view=impact&' is not valid: the item '' has no '='."
    );
}

#[test]
fn a_hash_at_the_start_and_the_empty_text() {
    assert_eq!(Position::parse("").expect("home").canonical(None), "");
    assert_eq!(Position::parse("#").expect("home").canonical(None), "");
    let position = Position::parse("#view=change").expect("a position");
    assert_eq!(position.view.as_deref(), Some("change"));
}

#[test]
fn the_values_are_decoded_and_a_plus_stays() {
    let position = Position::parse("sel=kv:A%2BB@w&open=a+b").expect("a position");
    assert_eq!(position.sel.as_deref(), Some("kv:A+B@w"));
    assert_eq!(position.open.as_deref(), Some("a+b"));
}

#[test]
fn the_canonical_text_of_the_examples_of_12f() {
    let canonical =
        |text: &str, home: Option<&str>| Position::parse(text).expect("a position").canonical(home);
    assert_eq!(canonical("view=structure", None), "");
    assert_eq!(canonical("view=change", None), "view=change");
    assert_eq!(
        canonical("open=crate:shop-api", None),
        "open=crate:shop-api"
    );
    assert_eq!(
        canonical(
            "sel=module:shop-api::auth&view=impact&open=crate:shop-api",
            None
        ),
        "view=impact&open=crate:shop-api&sel=module:shop-api::auth"
    );
    assert_eq!(canonical("open=", None), "");
    assert_eq!(canonical("open=", Some("crate:one")), "open=");
    assert_eq!(canonical("open=crate:one", Some("crate:one")), "");
    assert_eq!(canonical("sel=a%20b", None), "sel=a%20b");
}

#[test]
fn step_4_needs_a_part_of_the_map() {
    let position = Position::parse("open=&sel=crate:x").expect("a position");
    assert!(position.check(|name| name == "crate:x", |_| false).is_ok());
    let error = position
        .check(|_| false, |_| false)
        .expect_err("not a part");
    assert_eq!(
        error.message,
        "the position 'open=&sel=crate:x' is not valid: crate:x is not a part of this map."
    );
}

#[test]
fn an_address_that_the_page_follows() {
    let text = "follow=GET%20/books/%7Bid%7D";
    let position = Position::parse(text).expect("a position");
    assert_eq!(position.follow.as_deref(), Some("GET /books/{id}"));
    assert_eq!(position.canonical(None), text);
    assert!(
        position
            .check(|_| false, |own| own == "GET /books/{id}")
            .is_ok()
    );
    let error = position.check(|_| true, |_| false).expect_err("no address");
    assert!(
        error
            .message
            .ends_with("GET /books/{id} is not an address that this map can follow.")
    );
    for other in ["sel=a", "view=impact"] {
        let message = reason(&format!("follow=a&{other}"));
        assert!(message.ends_with(
            "'follow' cannot be together with 'sel', or with a view that is not 'change'."
        ));
    }
}

#[test]
fn an_address_in_one_change_has_the_view_and_the_commit() {
    let text = "view=change&commit=0123456789&follow=GET%20/books/%7Bid%7D";
    let position = Position::parse(text).expect("a position");
    assert_eq!(position.canonical(None), text);
    // A map that leaves the computer has no commit: its position is valid.
    let left = position.leaving().canonical(None);
    assert_eq!(left, "view=change&follow=GET%20/books/%7Bid%7D");
    assert!(Position::parse(&left).is_ok());
}

#[test]
fn a_commit_of_the_change_view_and_no_commit_in_a_map_that_leaves() {
    let text = "view=change&open=crate:x&commit=0123456789";
    let position = Position::parse(text).expect("a position");
    assert_eq!(position.canonical(None), text);
    assert_eq!(
        position.leaving().canonical(None),
        "view=change&open=crate:x"
    );
    for other in ["", "&view=impact"] {
        assert!(reason(&format!("commit=now{other}")).ends_with("'commit' needs 'view=change'."));
    }
}

#[test]
fn the_encoding_of_12f() {
    assert_eq!(encode("module:shop-api::routes"), "module:shop-api::routes");
    assert_eq!(encode("kv:CACHE@workers/a"), "kv:CACHE@workers/a");
    assert_eq!(encode("a+b c&d=e#f"), "a%2Bb%20c%26d%3De%23f");
    assert_eq!(encode("é"), "%C3%A9");
}
