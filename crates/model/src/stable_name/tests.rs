//! Each case of the grammar of the stable names (02d).

use super::{CrateKey, Folder, NameError, Qualifier, StableName};
use crate::kind::PartKind;
use crate::values::{Role, StoreKind};

fn folder(text: &str) -> Folder {
    Folder::new(text).expect("a valid folder")
}

fn module(key: &CrateKey, target: Option<&str>, path: &[&str]) -> String {
    StableName::of_module(key, target, path)
        .expect("a valid module path")
        .as_str()
        .to_owned()
}

#[test]
fn a_crate_with_a_unique_package_name_is_its_package_name() {
    let key = CrateKey::new("shop-api");
    assert_eq!(StableName::of_crate(&key).as_str(), "crate:shop-api");
}

#[test]
fn the_package_name_is_kept_as_written() {
    let key = CrateKey::new("shop_api");
    assert_eq!(StableName::of_crate(&key).as_str(), "crate:shop_api");
}

#[test]
fn a_crate_with_a_shared_package_name_takes_its_folder() {
    let key = CrateKey::with_folder("xtask", folder("tools/release"));
    assert_eq!(
        StableName::of_crate(&key).as_str(),
        "crate:xtask@tools/release"
    );
    let root = CrateKey::with_folder("xtask", Folder::root());
    assert_eq!(StableName::of_crate(&root).as_str(), "crate:xtask@.");
}

#[test]
fn a_module_is_its_crate_key_and_its_module_path() {
    let key = CrateKey::new("shop-api");
    assert_eq!(module(&key, None, &["routes"]), "module:shop-api::routes");
    assert_eq!(
        module(&key, None, &["routes", "orders"]),
        "module:shop-api::routes::orders"
    );
}

#[test]
fn a_module_of_a_crate_with_a_folder_takes_the_same_crate_key() {
    let key = CrateKey::with_folder("xtask", folder("tools/docs"));
    assert_eq!(
        module(&key, None, &["plan"]),
        "module:xtask@tools/docs::plan"
    );
}

#[test]
fn a_module_of_a_later_target_takes_the_target_name() {
    let key = CrateKey::new("shop-cli");
    assert_eq!(
        module(&key, Some("shop-migrate"), &["plan"]),
        "module:shop-cli~shop-migrate::plan"
    );
    assert_eq!(
        module(&key, Some("shop-migrate"), &["plan", "steps"]),
        "module:shop-cli~shop-migrate::plan::steps"
    );
    let with_folder = CrateKey::with_folder("xtask", folder("tools/docs"));
    assert_eq!(
        module(&with_folder, Some("gen"), &["plan"]),
        "module:xtask@tools/docs~gen::plan"
    );
}

#[test]
fn a_raw_identifier_loses_its_prefix() {
    let key = CrateKey::new("shop-api");
    assert_eq!(
        module(&key, None, &["r#type", "r#match"]),
        "module:shop-api::type::match"
    );
}

#[test]
fn a_module_needs_a_module_path() {
    let key = CrateKey::new("shop-api");
    assert_eq!(
        StableName::of_module(&key, None, &[]),
        Err(NameError::EmptyModulePath)
    );
    assert_eq!(
        StableName::of_module(&key, None, &["a", ""]),
        Err(NameError::EmptySegment)
    );
    assert_eq!(
        StableName::of_module(&key, None, &["r#"]),
        Err(NameError::EmptySegment)
    );
}

#[test]
fn a_go_module_is_the_folder_of_its_go_mod() {
    assert_eq!(
        StableName::of_go_module(&folder("tools/sync")).as_str(),
        "go-module:tools/sync"
    );
    assert_eq!(
        StableName::of_go_module(&Folder::root()).as_str(),
        "go-module:."
    );
}

#[test]
fn a_go_package_is_its_folder() {
    assert_eq!(
        StableName::of_go_package(&folder("tools/sync/internal/supplier")).as_str(),
        "go-package:tools/sync/internal/supplier"
    );
    assert_eq!(
        StableName::of_go_package(&Folder::root()).as_str(),
        "go-package:."
    );
    assert_eq!(
        StableName::of_go_package(&folder("internal/api")).as_str(),
        "go-package:internal/api"
    );
}

#[test]
fn a_data_store_is_its_kind_and_its_label() {
    let cases = [
        (StoreKind::D1, "shop-production", "d1:shop-production"),
        (StoreKind::R2, "shop-files", "r2:shop-files"),
        (StoreKind::Kv, "CACHE", "kv:CACHE"),
        (StoreKind::Queue, "shop-orders", "queue:shop-orders"),
        (
            StoreKind::DurableObject,
            "Counter",
            "durable-object:Counter",
        ),
    ];
    for (kind, label, name) in cases {
        assert_eq!(StableName::of_store(kind, label, None).as_str(), name);
    }
}

#[test]
fn a_data_store_with_a_qualifier_takes_it_after_the_label() {
    let in_folder = |text: &str| Some(Qualifier::Folder(folder(text)));
    assert_eq!(
        StableName::of_store(StoreKind::Kv, "CACHE", in_folder("workers/a")).as_str(),
        "kv:CACHE@workers/a"
    );
    assert_eq!(
        StableName::of_store(StoreKind::Kv, "CACHE", in_folder(".")).as_str(),
        "kv:CACHE@."
    );
    let script = Qualifier::script("shop-counter").expect("a script name");
    assert_eq!(
        StableName::of_store(StoreKind::DurableObject, "Counter", Some(script)).as_str(),
        "durable-object:Counter@shop-counter"
    );
}

#[test]
fn a_script_name_has_no_separator_of_a_stable_name() {
    assert!(Qualifier::script("shop_counter.v2").is_ok());
    for bad in ["", "a/b", "a:b", "a@b", "a~b"] {
        assert_eq!(
            Qualifier::script(bad),
            Err(NameError::BadScriptName(bad.to_owned())),
            "{bad:?}"
        );
    }
}

#[test]
fn the_characters_are_kept_as_in_the_code() {
    assert_eq!(
        StableName::of_go_package(&folder("cmd/größe")).as_str(),
        "go-package:cmd/größe"
    );
    assert_eq!(
        StableName::of_store(StoreKind::Kv, "a b\"c", None).as_str(),
        "kv:a b\"c"
    );
}

#[test]
fn a_folder_has_the_form_of_02d() {
    assert_eq!(folder(".").as_str(), ".");
    assert_eq!(folder("a").as_str(), "a");
    assert_eq!(folder("a/b.c/d").as_str(), "a/b.c/d");
    // A `\` is a byte of a name, not a separator (02a).
    assert_eq!(folder("back\\slash/a").as_str(), "back\\slash/a");
    for bad in ["", "/", "/a", "a/", "a//b", "./a", "a/.", "a/../b", ".."] {
        assert_eq!(
            Folder::new(bad),
            Err(NameError::BadFolder(bad.to_owned())),
            "{bad:?}"
        );
    }
}

#[test]
fn stable_names_sort_in_byte_order() {
    let mut names = [
        StableName::of_crate(&CrateKey::new("shop-store")),
        StableName::of_store(StoreKind::D1, "shop-production", None),
        StableName::of_crate(&CrateKey::new("shop-core")),
        StableName::of_crate(&CrateKey::new("Shop")),
    ];
    names.sort();
    let texts: Vec<&str> = names.iter().map(StableName::as_str).collect();
    assert_eq!(
        texts,
        [
            "crate:Shop",
            "crate:shop-core",
            "crate:shop-store",
            "d1:shop-production"
        ]
    );
}

#[test]
fn a_stable_name_is_a_json_string() {
    let name = StableName::of_crate(&CrateKey::new("shop-api"));
    assert_eq!(
        serde_json::to_string(&name).expect("written"),
        "\"crate:shop-api\""
    );
    let read: StableName = serde_json::from_str("\"crate:shop-api\"").expect("read");
    assert_eq!(read, name);
}

#[test]
fn a_part_of_a_later_kind_is_named_by_its_path() {
    const CLASS: PartKind = PartKind::new("ruby-class", Role::Inside, "class");
    let name = StableName::of_path(&CLASS, "app/models/order.rb").expect("a path");
    assert_eq!(name.as_str(), "ruby-class:app/models/order.rb");
    assert_eq!(name.key(), "app/models/order.rb");
    assert!(name.key_is_path());
    assert!(StableName::of_go_module(&Folder::root()).key_is_path());
    assert!(!StableName::of_crate(&CrateKey::new("shop")).key_is_path());
    assert!(!StableName::of_store(StoreKind::Kv, "CACHE", None).key_is_path());
    assert_eq!(
        StableName::of_path(&CLASS, ".").expect("the root").key(),
        "."
    );
    assert!(StableName::of_path(&CLASS, "../a").is_err());
}
