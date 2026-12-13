use std::collections::HashMap;

use ikarita_model::{Kind, Part, Place, StableName};

use super::{PagePaths, encode, encode_folder};

/// A part with its kind, label and parent.
fn part(name: &str, kind: Kind, label: &str, parent: Option<&str>) -> Part {
    Part {
        name: StableName::from_text(name),
        kind,
        label: label.to_owned(),
        parent: parent.map(StableName::from_text),
        outputs: Vec::new(),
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

/// The paths of the pages of the parts.
fn paths(parts: &[Part]) -> Vec<(String, String)> {
    let index: HashMap<&StableName, &Part> = parts.iter().map(|part| (&part.name, part)).collect();
    let paths = PagePaths::new(&index);
    parts
        .iter()
        .map(|part| (part.name.to_string(), paths.page(&part.name)))
        .collect()
}

#[test]
fn the_encoding_of_a_name() {
    assert_eq!(encode("shop-api"), "shop-api");
    assert_eq!(encode("Cart"), "+c+art");
    assert_eq!(encode("CACHE"), "+cache");
    assert_eq!(encode("aBc"), "a+b+c");
    assert_eq!(encode("café"), "caf~c3~a9");
    assert_eq!(encode("-a"), "~2da");
    assert_eq!(encode("a-"), "a~2d");
    assert_eq!(encode("a--b"), "a-~2db");
    assert_eq!(encode(".a.b."), "~2ea.b~2e");
    assert_eq!(encode("a b/c@d~e+f"), "a~20b~2fc~40d~7ee~2bf");
    assert_eq!(encode("x_1"), "x_1");
}

#[test]
fn the_encoding_of_a_folder() {
    assert_eq!(encode_folder("."), "@root");
    assert_eq!(encode_folder("tools/sync"), "tools-sync");
    assert_eq!(encode_folder("tools-sync"), "tools~2dsync");
    assert_eq!(encode_folder("api.v2"), "api~2ev2");
    assert_eq!(encode_folder("tools/my tools"), "tools-my~20tools");
}

/// The table of 09e, "The paths of the pages".
#[test]
fn the_paths_of_09e() {
    let long = "x".repeat(120);
    let long_name = format!("module:shop-api::{long}");
    let parts = vec![
        part("crate:shop-api", Kind::Crate, "shop-api", None),
        part(
            "module:shop-api::routes",
            Kind::Module,
            "routes",
            Some("crate:shop-api"),
        ),
        part(
            "module:shop-api::routes::orders",
            Kind::Module,
            "orders",
            Some("module:shop-api::routes"),
        ),
        part("crate:xtask@tools/release", Kind::Crate, "xtask", None),
        part(
            "module:xtask@tools/release::cli",
            Kind::Module,
            "cli",
            Some("crate:xtask@tools/release"),
        ),
        part("crate:xtask@.", Kind::Crate, "xtask", None),
        part("crate:shop-cli", Kind::Crate, "shop-cli", None),
        part(
            "module:shop-cli~shop-migrate::plan",
            Kind::Module,
            "plan",
            Some("crate:shop-cli"),
        ),
        part(
            "module:shop-api::Cart",
            Kind::Module,
            "Cart",
            Some("crate:shop-api"),
        ),
        part(
            "module:shop-api::cart",
            Kind::Module,
            "cart",
            Some("crate:shop-api"),
        ),
        part(
            "module:shop-api::con",
            Kind::Module,
            "con",
            Some("crate:shop-api"),
        ),
        part(
            "module:shop-api::café",
            Kind::Module,
            "café",
            Some("crate:shop-api"),
        ),
        part(&long_name, Kind::Module, &long, Some("crate:shop-api")),
        part("go-module:tools/sync", Kind::GoModule, "tools/sync", None),
        part("go-module:tools-sync", Kind::GoModule, "tools-sync", None),
        part("go-module:.", Kind::GoModule, "example.com/names", None),
        part(
            "go-package:tools/sync/internal/supplier",
            Kind::GoPackage,
            "internal/supplier",
            Some("go-module:tools/sync"),
        ),
        part(
            "go-package:tools/sync",
            Kind::GoPackage,
            ".",
            Some("go-module:tools/sync"),
        ),
        part(
            "go-package:tools/sync/cmd/shop-sync",
            Kind::GoPackage,
            "cmd/shop-sync",
            Some("go-module:tools/sync"),
        ),
        part(
            "go-package:api.v2",
            Kind::GoPackage,
            "api.v2",
            Some("go-module:."),
        ),
        part("d1:shop-production", Kind::D1, "shop-production", None),
        part("kv:CACHE", Kind::Kv, "CACHE", None),
        part("kv:CACHE@workers/a", Kind::Kv, "CACHE", None),
        part(
            "durable-object:Cart@shop-api",
            Kind::DurableObject,
            "Cart",
            None,
        ),
    ];
    let long_path = format!("crate/shop-api/{}~~13f05a0b594787f5.md", "x".repeat(80));
    let expected = [
        ("crate:shop-api", "crate/shop-api.md"),
        ("module:shop-api::routes", "crate/shop-api/routes.md"),
        (
            "module:shop-api::routes::orders",
            "crate/shop-api/routes/orders.md",
        ),
        ("crate:xtask@tools/release", "crate/xtask@tools-release.md"),
        (
            "module:xtask@tools/release::cli",
            "crate/xtask@tools-release/cli.md",
        ),
        ("crate:xtask@.", "crate/xtask@@root.md"),
        ("crate:shop-cli", "crate/shop-cli.md"),
        (
            "module:shop-cli~shop-migrate::plan",
            "crate/shop-cli/@shop-migrate/plan.md",
        ),
        ("module:shop-api::Cart", "crate/shop-api/+c+art.md"),
        ("module:shop-api::cart", "crate/shop-api/cart.md"),
        ("module:shop-api::con", "crate/shop-api/~63on.md"),
        ("module:shop-api::café", "crate/shop-api/caf~c3~a9.md"),
        (&long_name, &long_path),
        ("go-module:tools/sync", "go-module/tools-sync.md"),
        ("go-module:tools-sync", "go-module/tools~2dsync.md"),
        ("go-module:.", "go-module/@root.md"),
        (
            "go-package:tools/sync/internal/supplier",
            "go-module/tools-sync/internal-supplier.md",
        ),
        ("go-package:tools/sync", "go-module/tools-sync/@root.md"),
        (
            "go-package:tools/sync/cmd/shop-sync",
            "go-module/tools-sync/cmd-shop~2dsync.md",
        ),
        ("go-package:api.v2", "go-module/@root/api~2ev2.md"),
        ("d1:shop-production", "data-store/d1-shop-production.md"),
        ("kv:CACHE", "data-store/kv-+cache.md"),
        ("kv:CACHE@workers/a", "data-store/kv-+cache@workers-a.md"),
        (
            "durable-object:Cart@shop-api",
            "data-store/durable-object-+c+art@shop~2dapi.md",
        ),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(name, path)| ((*name).to_owned(), (*path).to_owned()))
        .collect();
    assert_eq!(paths(&parts), expected);
}

#[test]
fn each_reserved_name_is_escaped() {
    let mut parts = vec![part("crate:a", Kind::Crate, "a", None)];
    let names: Vec<String> = ["con", "prn", "aux", "nul"]
        .iter()
        .map(|name| (*name).to_owned())
        .chain((0..10).flat_map(|digit| [format!("com{digit}"), format!("lpt{digit}")]))
        .collect();
    for name in &names {
        parts.push(part(
            &format!("module:a::{name}"),
            Kind::Module,
            name,
            Some("crate:a"),
        ));
    }
    parts.push(part(
        "module:a::cons",
        Kind::Module,
        "cons",
        Some("crate:a"),
    ));
    parts.push(part("module:a::com", Kind::Module, "com", Some("crate:a")));
    let all = paths(&parts);
    for (stable_name, path) in &all[1..=names.len()] {
        let name = stable_name.rsplit("::").next().unwrap_or_default();
        let first = name.as_bytes()[0];
        assert_eq!(path, &format!("crate/a/~{first:02x}{}.md", &name[1..]));
    }
    assert_eq!(all[names.len() + 1].1, "crate/a/cons.md");
    assert_eq!(all[names.len() + 2].1, "crate/a/com.md");
}

#[test]
fn a_long_segment_never_ends_inside_an_escape() {
    // 79 letters, then `é`: the escape `~c3` would start at byte 79.
    let label = format!("{}é{}", "x".repeat(79), "y".repeat(30));
    let one = vec![
        part("crate:a", Kind::Crate, "a", None),
        part(
            &format!("module:a::{label}"),
            Kind::Module,
            &label,
            Some("crate:a"),
        ),
    ];
    let path = &paths(&one)[1].1;
    let file = path.trim_start_matches("crate/a/");
    assert!(file.starts_with(&format!("{}~~", "x".repeat(79))), "{file}");
    assert_eq!(file.len(), 79 + 2 + 16 + 3);
    // 78 letters, then `é`: `~c` would end the first 80 bytes.
    let label = format!("{}é{}", "x".repeat(78), "y".repeat(30));
    let two = vec![
        part("crate:a", Kind::Crate, "a", None),
        part(
            &format!("module:a::{label}"),
            Kind::Module,
            &label,
            Some("crate:a"),
        ),
    ];
    let path = &paths(&two)[1].1;
    assert!(
        path.starts_with(&format!("crate/a/{}~~", "x".repeat(78))),
        "{path}"
    );
}

#[test]
fn the_modules_inside_a_long_module_are_in_its_folder() {
    let long = "x".repeat(120);
    let parts = vec![
        part("crate:a", Kind::Crate, "a", None),
        part(
            &format!("module:a::{long}"),
            Kind::Module,
            &long,
            Some("crate:a"),
        ),
        part(
            &format!("module:a::{long}::b"),
            Kind::Module,
            "b",
            Some(&format!("module:a::{long}")),
        ),
    ];
    let all = paths(&parts);
    let folder = all[1].1.trim_end_matches(".md");
    assert_eq!(all[2].1, format!("{folder}/b.md"));
}

/// OKF reserves `index.md` and `log.md` at each level (09a, "Reserved
/// names"), for the page and for the folder of a part.
#[test]
fn index_and_log_are_escaped() {
    let parts = vec![
        part("crate:a", Kind::Crate, "a", None),
        part("module:a::index", Kind::Module, "index", Some("crate:a")),
        part("module:a::log", Kind::Module, "log", Some("crate:a")),
        part("module:a::Index", Kind::Module, "Index", Some("crate:a")),
        part("module:a::LOG", Kind::Module, "LOG", Some("crate:a")),
        part(
            "module:a::index::log",
            Kind::Module,
            "log",
            Some("module:a::index"),
        ),
        part(
            "module:a::indexes",
            Kind::Module,
            "indexes",
            Some("crate:a"),
        ),
        part("crate:index", Kind::Crate, "index", None),
        part("go-package:log", Kind::GoPackage, "log", None),
    ];
    let expected = [
        ("crate:a", "crate/a.md"),
        ("module:a::index", "crate/a/~69ndex.md"),
        ("module:a::log", "crate/a/~6cog.md"),
        // E writes upper case as `+`: the segment is not `index` or `log`.
        ("module:a::Index", "crate/a/+i+ndex.md"),
        ("module:a::LOG", "crate/a/+log.md"),
        ("module:a::index::log", "crate/a/~69ndex/~6cog.md"),
        ("module:a::indexes", "crate/a/indexes.md"),
        ("crate:index", "crate/~69ndex.md"),
        // With no parent: the folder of its Go module, then its label (F).
        ("go-package:log", "go-module/~6cog/~6cog.md"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(name, path)| ((*name).to_owned(), (*path).to_owned()))
        .collect();
    assert_eq!(paths(&parts), expected);
}
