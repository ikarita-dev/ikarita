//! The tests of `example-shop` that need no expected file: the relations
//! of its crates from the facts of the Rust reader (16c, step 6; 03f), and
//! a `PATH` with no `cargo` or with no `go` (03d, "A missing command").

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use ikarita::errors::ErrorMessage;
use ikarita::messages::read_from_files;
use ikarita_core::map_tree;
use ikarita_exec::LanguageRunner;
use ikarita_model::{NAME, Reader, StableName, UsesFact, UsesTarget};
use ikarita_reader_rust::RustReader;

use super::harness;

/// The folder `repo/` of `example-shop`.
pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples/example-shop/repo")
}

pub fn tree() -> harness::RepoCopy {
    harness::tree_of_folder(&repo()).expect("example-shop can be read")
}

/// One fact as one line: from, to (or the kind and name of `toName`),
/// fact, place.
fn line(fact: &UsesFact) -> String {
    let to = match &fact.target {
        UsesTarget::Part(to) => to.to_string(),
        UsesTarget::Shared(shared) => format!("{} {}", shared.kind, shared.name),
    };
    let at = fact
        .place
        .line
        .map_or_else(|| "null".to_owned(), |line| line.to_string());
    format!("{} {to} {} {}:{at}", fact.from, fact.fact, fact.place.path)
}

/// The facts "uses" of 03f: the Cargo dependencies, each `use` item and
/// each binding name of "The use items, the bindings and the imports".
const FACTS: [&str; 35] = [
    "crate:shop-admin crate:shop-core cargo-dependency crates/shop-admin/Cargo.toml:9",
    "crate:shop-admin crate:shop-store cargo-dependency crates/shop-admin/Cargo.toml:10",
    "crate:shop-api crate:shop-core cargo-dependency crates/shop-api/Cargo.toml:12",
    "crate:shop-api crate:shop-notify cargo-dependency crates/shop-api/Cargo.toml:13",
    "crate:shop-api crate:shop-store cargo-dependency crates/shop-api/Cargo.toml:14",
    "crate:shop-api r2 FILES binding crates/shop-api/src/lib.rs:40",
    "crate:shop-cli crate:shop-core cargo-dependency crates/shop-cli/Cargo.toml:14",
    "crate:shop-cli crate:shop-store cargo-dependency crates/shop-cli/Cargo.toml:15",
    "crate:shop-notify crate:shop-core cargo-dependency crates/shop-notify/Cargo.toml:9",
    "crate:shop-store crate:shop-core cargo-dependency crates/shop-store/Cargo.toml:9",
    "module:shop-api::auth module:shop-api::error use-line crates/shop-api/src/auth.rs:3",
    "module:shop-api::auth module:shop-api::state use-line crates/shop-api/src/auth.rs:4",
    "module:shop-api::mcp crate:shop-core use-line crates/shop-api/src/mcp.rs:3",
    "module:shop-api::mcp module:shop-api::auth use-line crates/shop-api/src/mcp.rs:4",
    "module:shop-api::mcp module:shop-api::error use-line crates/shop-api/src/mcp.rs:5",
    "module:shop-api::mcp module:shop-api::state use-line crates/shop-api/src/mcp.rs:6",
    "module:shop-api::routes::orders crate:shop-core use-line crates/shop-api/src/routes/orders.rs:3",
    "module:shop-api::routes::orders crate:shop-notify use-line crates/shop-api/src/routes/orders.rs:5",
    "module:shop-api::routes::orders module:shop-api::routes::products use-line crates/shop-api/src/routes/orders.rs:4",
    "module:shop-api::routes::products crate:shop-core use-line crates/shop-api/src/routes/products.rs:3",
    "module:shop-api::routes::products r2 FILES binding crates/shop-api/src/routes/products.rs:25",
    "module:shop-api::routes::refunds crate:shop-core use-line crates/shop-api/src/routes/refunds.rs:4",
    "module:shop-api::routes::refunds crate:shop-notify use-line crates/shop-api/src/routes/refunds.rs:5",
    "module:shop-api::routes::refunds module:shop-api::auth use-line crates/shop-api/src/routes/refunds.rs:6",
    "module:shop-api::routes::refunds module:shop-api::error use-line crates/shop-api/src/routes/refunds.rs:7",
    "module:shop-api::routes::refunds module:shop-api::routes::orders use-line crates/shop-api/src/routes/refunds.rs:3",
    "module:shop-api::routes::refunds module:shop-api::state use-line crates/shop-api/src/routes/refunds.rs:8",
    "module:shop-api::state crate:shop-store use-line crates/shop-api/src/state.rs:1",
    "module:shop-core::order module:shop-core::pricing use-line crates/shop-core/src/order.rs:3",
    "module:shop-core::pricing module:shop-core::order use-line crates/shop-core/src/pricing.rs:3",
    "module:shop-store::files r2 FILES binding crates/shop-store/src/lib.rs:15",
    "module:shop-store::migrate d1 DB binding crates/shop-store/src/migrate.rs:8",
    "module:shop-store::orders crate:shop-core use-line crates/shop-store/src/orders.rs:3",
    "module:shop-store::orders d1 DB binding crates/shop-store/src/orders.rs:14",
    "module:shop-store::products d1 DB binding crates/shop-store/src/products.rs:12",
];

/// The top part of a stable name of the Rust reader: its crate.
fn top(name: &StableName) -> String {
    let text = name.to_string();
    let rest = text.strip_prefix("module:").unwrap_or(&text);
    let key = rest.split("::").next().unwrap_or(rest);
    if text.starts_with("module:") {
        format!("crate:{key}")
    } else {
        text
    }
}

#[test]
fn the_rust_reader_gives_the_relations_of_example_shop() {
    let copy = tree();
    let tree = copy.tree.clone();
    let runner = LanguageRunner::new(&tree.root).expect("a runner for example-shop");
    let facts = RustReader
        .read(&tree, &runner)
        .expect("the Rust reader reads example-shop");
    let lines: Vec<String> = facts.uses.iter().map(line).collect();
    assert_eq!(lines, FACTS);
    // Each binding name of example-shop is a string literal.
    assert!(
        facts.not_looked_for.iter().all(|entry| entry.text
            != "binding names that are not a string literal or a string constant")
    );
    // Level 1: each fact on the crates that contain its parts, without
    // the facts inside one crate (03f, "Level 1").
    let level: BTreeSet<String> = facts
        .uses
        .iter()
        .filter_map(|fact| {
            let from = top(&fact.from);
            let to = match &fact.target {
                UsesTarget::Part(to) => top(to),
                UsesTarget::Shared(shared) => format!("{} {}", shared.kind, shared.name),
            };
            (from != to).then(|| format!("{from} {to}"))
        })
        .collect();
    let expected: BTreeSet<String> = [
        "crate:shop-admin crate:shop-core",
        "crate:shop-admin crate:shop-store",
        "crate:shop-api crate:shop-core",
        "crate:shop-api crate:shop-notify",
        "crate:shop-api crate:shop-store",
        "crate:shop-api r2 FILES",
        "crate:shop-cli crate:shop-core",
        "crate:shop-cli crate:shop-store",
        "crate:shop-notify crate:shop-core",
        "crate:shop-store crate:shop-core",
        "crate:shop-store d1 DB",
        "crate:shop-store r2 FILES",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(level, expected);
}

/// The test with no `cargo`: a `PATH` with no `cargo` stops the run with
/// the message of `missing-command`, and no map is made.
#[test]
fn a_path_with_no_cargo_stops_with_no_map() {
    let copy = tree();
    let tree = copy.tree.clone();
    let runner = LanguageRunner::with_path(&tree.root, Some(OsString::new()))
        .expect("a runner for the example");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let Err(error) = map_tree(&tree, &readers, &runner, None) else {
        panic!("the run made a map with no cargo");
    };
    let message = ErrorMessage::of_core(&error);
    assert_eq!(message.code, "missing-command");
    assert_eq!(
        message.standard_error(),
        format!(
            "{NAME}: the command \"cargo\" is needed for Cargo.toml and was not found. Install Rust from https://rustup.rs, then run the command again.\n"
        )
    );
}

/// A temporary folder that holds only a link `cargo` to the `cargo` of the
/// test, so that a `PATH` with only this folder has `cargo` and no `go`.
struct CargoOnly(PathBuf);

impl CargoOnly {
    fn new() -> Self {
        let cargo = std::env::var_os("CARGO").expect("cargo test sets CARGO");
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos());
        let folder =
            std::env::temp_dir().join(format!("cargo-only-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a temporary folder");
        std::os::unix::fs::symlink(&cargo, folder.join("cargo")).expect("a link to cargo");
        CargoOnly(folder)
    }
}

impl Drop for CargoOnly {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The test with no `go` (05a, "When go cannot answer"): the map is the
/// expected one, and the run says why the packages come from the files.
#[test]
fn a_path_with_no_go_gives_the_same_map_and_says_it() {
    let copy = tree();
    let tree = copy.tree.clone();
    let folder = CargoOnly::new();
    let runner = LanguageRunner::with_path(&tree.root, Some(folder.0.clone().into_os_string()))
        .expect("a runner for the example");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let made = map_tree(&tree, &readers, &runner, None).expect("a map with no go");
    let with_go = LanguageRunner::new(&tree.root).expect("a runner for the example");
    let expected = map_tree(&tree, &readers, &with_go, None).expect("a map with go");
    assert_eq!(made.map, expected.map);
    assert_eq!(expected.from_files, []);
    let warning = read_from_files(&made.from_files).expect("a warning");
    assert_eq!(warning.code, "read-from-files");
    assert_eq!(
        warning.message,
        format!(
            "the command \"go\" is needed for tools/sync/go.mod and was not found. {NAME} read the packages from the files and downloaded nothing. The map has each package, but go did not check the list."
        )
    );
}

/// The relations of `example-shop-before` (03f, "example-shop-before"):
/// the Cargo dependency of `shop-legacy-export`, and nothing of
/// `shop-notify`.
#[test]
fn the_rust_reader_gives_the_relations_of_example_shop_before() {
    let repo =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples/example-shop-before/repo");
    let copy = harness::tree_of_folder(&repo).expect("example-shop-before can be read");
    let tree = copy.tree.clone();
    let runner = LanguageRunner::new(&tree.root).expect("a runner for the example");
    let facts = RustReader
        .read(&tree, &runner)
        .expect("the Rust reader reads example-shop-before");
    let lines: Vec<String> = facts.uses.iter().map(line).collect();
    assert!(lines.contains(
        &"crate:shop-legacy-export crate:shop-store cargo-dependency crates/shop-legacy-export/Cargo.toml:9"
            .to_owned()
    ));
    assert!(
        lines
            .iter()
            .all(|line| !line.contains("notify") && !line.contains("refunds"))
    );
    // The same facts as example-shop for the parts that did not change.
    assert!(lines.contains(
        &"module:shop-api::routes::orders crate:shop-core use-line crates/shop-api/src/routes/orders.rs:3"
            .to_owned()
    ));
    assert!(lines.contains(
        &"module:shop-api::routes::orders module:shop-api::routes::products use-line crates/shop-api/src/routes/orders.rs:4"
            .to_owned()
    ));
    // The 35 facts of example-shop, without the 9 of shop-notify and of
    // routes::refunds, and with the one of shop-legacy-export.
    assert_eq!(lines.len(), FACTS.len() - 9 + 1);
}
