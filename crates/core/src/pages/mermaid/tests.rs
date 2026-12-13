use ikarita_model::{Kind, Output, Part, Place, StableName};

use super::{escape_label, identifier, label};

fn part(name: &str, kind: Kind, label: &str, outputs: Vec<Output>) -> Part {
    Part {
        name: StableName::from_text(name),
        kind,
        label: label.to_owned(),
        parent: None,
        outputs,
        description: None,
        facts: Vec::new(),
        tags: Vec::new(),
        entry_points: Vec::new(),
        pages: Vec::new(),
        code: Place::file("a.rs"),
        span: None,
        files: Vec::new(),
    }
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
        Kind::Crate,
        "shop-cli",
        vec![Output::Library, Output::Binary],
    );
    assert_eq!(label(&cli), "\"crate shop-cli · library, binary\"");
    let module = part("module:shop-api::routes", Kind::Module, "routes", vec![]);
    assert_eq!(label(&module), "\"module routes\"");
    let go = part("go-module:tools/sync", Kind::GoModule, "tools/sync", vec![]);
    assert_eq!(label(&go), "\"Go module tools/sync\"");
    let package = part(
        "go-package:tools/sync/internal/supplier",
        Kind::GoPackage,
        "internal/supplier",
        vec![Output::Library],
    );
    assert_eq!(
        label(&package),
        "\"Go package internal/supplier · library\""
    );
    let store = part("kv:CACHE@workers/a", Kind::Kv, "CACHE", vec![]);
    assert_eq!(label(&store), "\"KV namespace CACHE@workers/a\"");
}

#[test]
fn the_escape_of_a_label() {
    assert_eq!(
        escape_label("a\"#&<>`\u{1}\u{7f}é·"),
        "a#34;#35;#38;#60;#62;#96;#1;#127;é·"
    );
}
