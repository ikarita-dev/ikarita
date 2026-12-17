use ikarita_model::{Form, Output, Part, PartKind, Place, Role};

use super::{escape_label, identifier, label, shape};
use crate::tests::kinds::{CRATE, GO_MODULE, GO_PACKAGE, KV, MODULE, map_part};

fn part(name: &str, kind: &PartKind, label: &str, outputs: Vec<Output>) -> Part {
    let mut part = map_part(name, kind, label, None, Place::file("a.rs"));
    part.outputs = outputs;
    part
}

#[test]
fn the_identifiers_of_09b() {
    assert_eq!(identifier("crate/shop-api.md"), "crate__shop_api");
    assert_eq!(
        identifier("crate/shop-api/routes/orders.md"),
        "crate__shop_api__routes__orders"
    );
    assert_eq!(
        identifier("data-store/kv-+cache.md"),
        "data_store__kv__Pcache"
    );
    assert_eq!(
        identifier("go-module/tools-sync/@root.md"),
        "go_module__tools_sync___Aroot"
    );
    assert_eq!(identifier("crate/a_b.c~2d.md"), "crate__a_Ub_Dc_T2d");
}

#[test]
fn the_label_of_each_kind() {
    let cli = part(
        "crate:shop-cli",
        &CRATE,
        "shop-cli",
        vec![Output::Library, Output::Binary],
    );
    assert_eq!(label(&cli), "\"crate shop-cli · library, binary\"");
    let module = part("module:shop-api::routes", &MODULE, "routes", vec![]);
    assert_eq!(label(&module), "\"module routes\"");
    let go = part("go-module:tools/sync", &GO_MODULE, "tools/sync", vec![]);
    assert_eq!(label(&go), "\"Go module tools/sync\"");
    let package = part(
        "go-package:tools/sync/internal/supplier",
        &GO_PACKAGE,
        "internal/supplier",
        vec![Output::Library],
    );
    assert_eq!(
        label(&package),
        "\"Go package internal/supplier · library\""
    );
    let store = part("kv:CACHE@workers/a", &KV, "CACHE", vec![]);
    assert_eq!(label(&store), "\"KV namespace CACHE@workers/a\"");
}

/// An output that the kind word says is not written again (D242), and a
/// word of today with no such word keeps each output.
#[test]
fn a_label_has_no_double_word() {
    let cases = [
        ("Vite website", vec![Output::Website], ""),
        ("library", vec![Output::Library], ""),
        ("Worker", vec![Output::Worker], ""),
        ("Node.js program", vec![Output::Binary], ""),
        (
            "command-line program",
            vec![Output::Library, Output::Binary],
            " · library",
        ),
        ("Next.js app", vec![Output::Website], " · website"),
        ("crate", vec![Output::Worker], " · Worker"),
    ];
    for (word, outputs, end) in cases {
        let mut shop = part("crate:shop", &CRATE, "shop", outputs);
        shop.word = word.into();
        assert_eq!(label(&shop), format!("\"{word} shop{end}\""));
    }
}

#[test]
fn the_escape_of_a_label() {
    assert_eq!(
        escape_label("a\"#&<>`\u{1}\u{7f}é·"),
        "a#34;#35;#38;#60;#62;#96;#1;#127;é·"
    );
}

#[test]
fn each_role_has_its_own_shape_and_the_form_cut_is_the_second_shape_of_code() {
    let all = [
        shape(Role::App, Form::Plain),
        shape(Role::App, Form::Cut),
        shape(Role::Inside, Form::Plain),
        shape(Role::Inside, Form::Cut),
        shape(Role::Data, Form::Plain),
        shape(Role::Outside, Form::Plain),
        shape(Role::Job, Form::Plain),
    ];
    let different: std::collections::HashSet<_> = all.iter().collect();
    assert_eq!(different.len(), all.len());
}
