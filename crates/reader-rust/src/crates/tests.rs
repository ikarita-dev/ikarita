use super::*;

fn target(name: &str, root: &str, library: bool, cdylib: bool) -> CrateTarget {
    CrateTarget {
        name: name.to_owned(),
        root: root.to_owned(),
        library,
        cdylib,
        edition_2015: false,
    }
}

fn a_crate(targets: Vec<CrateTarget>, normal: &[&str]) -> Crate {
    Crate {
        package: "shop".to_owned(),
        manifest: "shop/Cargo.toml".to_owned(),
        folder: "shop".to_owned(),
        workspace_root: String::new(),
        description: None,
        targets,
        other_files: Vec::new(),
        normal: normal.iter().map(|name| (*name).to_owned()).collect(),
        path_dependencies: Vec::new(),
        catalog: Vec::new(),
    }
}

#[test]
fn the_outputs_of_04a() {
    let lib = || target("shop", "shop/src/lib.rs", true, false);
    let cdylib = || target("shop", "shop/src/lib.rs", true, true);
    let bin = || target("shop", "shop/src/main.rs", false, false);
    let cases: Vec<(Crate, Vec<Output>)> = vec![
        (
            a_crate(vec![lib(), bin()], &[]),
            vec![Output::Library, Output::Binary],
        ),
        (a_crate(vec![cdylib()], &["worker"]), vec![Output::Worker]),
        (
            a_crate(vec![lib(), bin()], &["tauri"]),
            vec![Output::DesktopApp],
        ),
        (a_crate(vec![lib()], &["tauri"]), vec![Output::Library]),
        (a_crate(vec![cdylib()], &[]), vec![Output::Library]),
        (a_crate(vec![lib()], &["worker"]), vec![Output::Library]),
        (
            a_crate(vec![cdylib(), bin()], &["worker"]),
            vec![Output::Binary, Output::Worker],
        ),
        (
            a_crate(vec![cdylib(), bin()], &["worker", "tauri"]),
            vec![Output::Worker, Output::DesktopApp],
        ),
        (a_crate(vec![bin()], &[]), vec![Output::Binary]),
    ];
    for (made, outputs) in cases {
        assert_eq!(made.outputs(), outputs, "{:?}", made.targets);
    }
}

#[test]
fn the_tags_are_the_listed_normal_dependencies_in_byte_order() {
    let made = a_crate(vec![], &["worker", "serde", "axum", "sea-orm", "tokio"]);
    assert_eq!(made.tags(), ["axum", "sea-orm", "worker"]);
}

#[test]
fn the_main_target_is_the_library_then_src_main_then_the_first_bin() {
    let with_lib = a_crate(
        vec![
            target("shop", "shop/src/lib.rs", true, false),
            target("a", "shop/src/bin/a.rs", false, false),
        ],
        &[],
    );
    assert_eq!(
        with_lib.main_target().map(|target| target.root.as_str()),
        Some("shop/src/lib.rs")
    );
    let with_main = a_crate(
        vec![
            target("admin", "shop/src/bin/admin.rs", false, false),
            target("shop", "shop/src/main.rs", false, false),
        ],
        &[],
    );
    assert_eq!(
        with_main.main_target().map(|target| target.name.as_str()),
        Some("shop")
    );
    let bins = a_crate(
        vec![
            target("alpha", "shop/src/bin/alpha.rs", false, false),
            target("zeta", "shop/src/bin/zeta.rs", false, false),
        ],
        &[],
    );
    assert_eq!(
        bins.main_target().map(|target| target.name.as_str()),
        Some("alpha")
    );
}

#[test]
fn two_crates_with_one_name_take_their_folder() {
    let mut one = a_crate(vec![], &[]);
    one.package = "xtask".to_owned();
    one.folder = String::new();
    one.manifest = "Cargo.toml".to_owned();
    let mut two = one.clone();
    two.folder = "tools/release".to_owned();
    two.manifest = "tools/release/Cargo.toml".to_owned();
    let other = a_crate(vec![], &[]);
    let keys = keys(&[one, two, other]).unwrap_or_default();
    let texts: Vec<(String, String)> = keys
        .into_iter()
        .map(|(manifest, key)| (manifest, key.to_string()))
        .collect();
    assert_eq!(
        texts,
        [
            ("Cargo.toml".to_owned(), "xtask@.".to_owned()),
            ("shop/Cargo.toml".to_owned(), "shop".to_owned()),
            (
                "tools/release/Cargo.toml".to_owned(),
                "xtask@tools/release".to_owned()
            ),
        ]
    );
}

fn dependency(
    name: &str,
    rename: Option<&str>,
    kind: Option<&str>,
) -> crate::workspaces::Dependency {
    crate::workspaces::Dependency {
        name: name.to_owned(),
        normal: kind.is_none(),
        rename: rename.map(str::to_owned),
        folder: None,
        missing: None,
        req: "*".to_owned(),
        features: vec!["sqlite".to_owned(), "postgres".to_owned()],
    }
}

#[test]
fn the_extern_name_of_a_dependency_of_the_catalog() {
    let found = catalog_dependencies(&[
        dependency("async-stripe", None, None),
        dependency("sqlx", Some("db"), None),
        dependency("tokio-postgres", None, None),
        dependency("rusqlite", None, Some("dev")),
        dependency("serde", None, None),
    ]);
    let names: Vec<(&str, &str, &str)> = found
        .iter()
        .map(|dep| {
            (
                dep.package.as_str(),
                dep.key.as_str(),
                dep.extern_name.as_str(),
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            ("async-stripe", "async-stripe", "stripe"),
            ("sqlx", "db", "db"),
            ("tokio-postgres", "tokio-postgres", "tokio_postgres"),
        ]
    );
    assert_eq!(found[0].version, None);
    assert_eq!(found[1].features, ["postgres", "sqlite"]);
}

#[test]
fn the_files_ahead_are_those_below_the_roots_without_the_ones_of_another_crate() {
    let set: BTreeSet<String> = [
        "shop/build.rs",
        "shop/lib.rs",
        "shop/note.txt",
        "shop/part/a.rs",
        "shop/plugin/lib.rs",
        "shop/src/bin/tool.rs",
        "shop/src/main.rs",
        "shop/src/tests/a.rs",
        "shop/tests/all.rs",
        "shopping/src/lib.rs",
    ]
    .map(str::to_owned)
    .into();
    let folders = BTreeSet::from(["shop", "shop/plugin", "shopping"]);
    let main = target("shop", "shop/src/main.rs", false, false);
    let tool = target("tool", "shop/src/bin/tool.rs", false, false);
    let item = a_crate(vec![main.clone(), tool.clone()], &[]);
    let files: Vec<&str> = source_files(&item, &set, &folders).into_iter().collect();
    let below = [
        "shop/src/bin/tool.rs",
        "shop/src/main.rs",
        "shop/src/tests/a.rs",
    ];
    assert_eq!(files, below);
    // A root file in the folder of the crate.
    let lib = target("shop", "shop/lib.rs", true, false);
    let item = a_crate(vec![lib, main, tool], &[]);
    let files: Vec<&str> = source_files(&item, &set, &folders).into_iter().collect();
    let mut all = vec!["shop/build.rs", "shop/lib.rs", "shop/part/a.rs"];
    all.extend(below);
    assert_eq!(files, all);
}
