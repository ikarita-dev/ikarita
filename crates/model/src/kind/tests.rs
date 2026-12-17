//! The open list of kinds (02a): a machine value, with the role, the form
//! and the word that the reader declares.

use super::{Kind, PartKind};
use crate::values::{Form, Role, StoreKind};

const CLASS: PartKind = PartKind::new("ruby-class", Role::Inside, "class").cut();

#[test]
fn a_kind_is_declared_with_its_role_its_form_and_its_word() {
    assert_eq!(CLASS.role, Role::Inside);
    assert_eq!(CLASS.form, Form::Cut);
    assert_eq!(CLASS.word, "class");
    assert_eq!(
        PartKind::new("crate", Role::App, "crate").form,
        Form::Plain,
        "the plain form is the default"
    );
}

#[test]
fn a_kind_is_its_text_in_json_and_no_kind_is_unknown() {
    let kind = Kind::from(&CLASS);
    let json = serde_json::to_string(&kind).expect("written");
    assert_eq!(json, "\"ruby-class\"");
    assert_eq!(serde_json::from_str::<Kind>(&json).expect("read"), kind);
    assert!(serde_json::from_str::<Kind>("\"a-kind-of-a-later-reader\"").is_ok());
}

#[test]
fn a_machine_value_has_lowercase_letters_digits_and_hyphens() {
    for (text, valid) in [
        ("d1", true),
        ("go-module", true),
        ("", false),
        ("1d", false),
        ("Crate", false),
        ("go module", false),
        ("a:b", false),
    ] {
        let kind: Kind = serde_json::from_str(&format!("\"{text}\"")).expect("a text");
        assert_eq!(kind.is_valid(), valid, "{text:?}");
    }
}

#[test]
fn a_kind_of_a_binding_is_the_kind_of_its_data_store() {
    for store in StoreKind::ALL {
        assert_eq!(Kind::from(*store).as_str(), store.as_str());
    }
}
