use std::collections::BTreeSet;

use ikarita_model::{CrateKey, Facts, StoreKind};

use super::*;
use crate::crates::{CrateTarget, PathDependency};
use crate::parts::{TreeFiles, add_crate};
use crate::source::Sources;

pub(crate) fn target(name: &str, root: &str, library: bool) -> CrateTarget {
    CrateTarget {
        name: name.to_owned(),
        root: root.to_owned(),
        library,
        cdylib: false,
        edition_2015: false,
    }
}

pub(crate) fn a_crate(
    package: &str,
    targets: Vec<CrateTarget>,
    normal: &[&str],
    paths: &[&str],
) -> Crate {
    Crate {
        package: package.to_owned(),
        manifest: format!("{package}/Cargo.toml"),
        folder: package.to_owned(),
        workspace_root: String::new(),
        description: None,
        targets,
        other_files: Vec::new(),
        normal: normal.iter().map(|name| (*name).to_owned()).collect(),
        path_dependencies: paths
            .iter()
            .map(|name| PathDependency {
                name: (*name).to_owned(),
                rename: None,
                folder: (*name).to_owned(),
            })
            .collect(),
        catalog: Vec::new(),
    }
}

/// The facts of the code of the crates, from the texts of their files.
pub(super) fn facts_of(
    crates: &[Crate],
    texts: &[(&str, &str)],
) -> (Vec<String>, Vec<NotLookedFor>) {
    let set: BTreeSet<String> = texts.iter().map(|(path, _)| (*path).to_owned()).collect();
    let read = |_: &str| None;
    let files = TreeFiles {
        set: &set,
        read: &read,
    };
    let mut sources = Sources::from_texts(texts);
    let mut facts = Facts::default();
    let codes: Vec<CrateCode> = crates
        .iter()
        .map(|item| {
            let key = CrateKey::new(&item.package);
            add_crate(item, &key, &files, &mut sources, &mut facts).expect("valid names")
        })
        .collect();
    let (uses, entries, _) = code_facts(crates, &codes, &facts.parts);
    let shown = uses
        .iter()
        .map(|fact| {
            let to = match &fact.target {
                UsesTarget::Part(to) => to.to_string(),
                UsesTarget::Shared(shared) => format!("{}:{}", shared.kind, shared.name),
            };
            let line = fact.place.line.unwrap_or(0);
            format!(
                "{} {to} {} {}:{line}",
                fact.from, fact.fact, fact.place.path
            )
        })
        .collect();
    (shown, entries)
}

#[test]
fn one_fact_for_each_pair_fact_and_file_with_the_lowest_line_and_no_containment() {
    let crates = vec![
        a_crate(
            "app",
            vec![target("app", "app/src/lib.rs", true)],
            &[],
            &["core"],
        ),
        a_crate(
            "core",
            vec![target("core", "core/src/lib.rs", true)],
            &[],
            &[],
        ),
    ];
    let texts = [
        ("app/src/lib.rs", "mod api;\nmod jobs;\nuse jobs::Job;\n"),
        (
            "app/src/api.rs",
            "mod handlers;\nuse core::money::Money;\nuse core::money::Rate;\nfn f() { core::money::convert(); self::handlers::run(); }\nuse crate::jobs::Job;\n",
        ),
        (
            "app/src/api/handlers.rs",
            "use super::f;\nuse crate::api;\nuse crate::jobs;\n",
        ),
        ("app/src/jobs.rs", "pub struct Job;\n"),
        ("core/src/lib.rs", "pub mod money;\n"),
        ("core/src/money.rs", "pub struct Money;\n"),
    ];
    let (facts, entries) = facts_of(&crates, &texts);
    assert_eq!(
        facts,
        vec![
            "module:app::api module:app::jobs use-line app/src/api.rs:5",
            "module:app::api module:core::money use-line app/src/api.rs:2",
            "module:app::api module:core::money path app/src/api.rs:4",
            "module:app::api::handlers module:app::jobs use-line app/src/api/handlers.rs:3",
        ]
    );
    assert!(entries.is_empty());
}

#[test]
fn a_bin_names_its_own_library_and_extern_crate_as_gives_one_more_name() {
    let crates = vec![
        a_crate(
            "app",
            vec![
                target("app", "app/src/lib.rs", true),
                target("app", "app/src/main.rs", false),
            ],
            &[],
            &["core"],
        ),
        a_crate(
            "core",
            vec![target("core", "core/src/lib.rs", true)],
            &[],
            &[],
        ),
    ];
    let texts = [
        ("app/src/lib.rs", "pub mod model;\n"),
        ("app/src/model.rs", "pub struct Item;\n"),
        ("app/src/main.rs", "extern crate core as old;\nmod cli;\n"),
        ("app/src/cli.rs", "use app::model::Item;\nuse old::money;\n"),
        ("core/src/lib.rs", "pub mod money;\n"),
        ("core/src/money.rs", "\n"),
    ];
    let (facts, _) = facts_of(&crates, &texts);
    assert_eq!(
        facts,
        vec![
            "module:app::cli module:app::model use-line app/src/cli.rs:1",
            "module:app::cli module:core::money use-line app/src/cli.rs:2",
        ]
    );
}

#[test]
fn binding_names_only_in_a_crate_with_a_normal_dependency_on_worker() {
    let code = "mod files {\n    fn f(env: Env) { env.bucket(\"FILES\"); }\n}\nfn g(env: Env) {\n    env.d1(\"DB\");\n    env.d1(\"DB\");\n    env.kv(NAME);\n}\n";
    let with = vec![a_crate(
        "store",
        vec![target("store", "store/src/lib.rs", true)],
        &["worker"],
        &[],
    )];
    let (facts, entries) = facts_of(&with, &[("store/src/lib.rs", code)]);
    assert_eq!(
        facts,
        vec![
            "crate:store d1:DB binding store/src/lib.rs:5",
            "module:store::files r2:FILES binding store/src/lib.rs:2",
        ]
    );
    assert_eq!(
        entries,
        vec![NotLookedFor {
            text: NOT_LITERAL.to_owned(),
            place: Some(Place::line("store/src/lib.rs", 7)),
        }]
    );
    let without = vec![a_crate(
        "store",
        vec![target("store", "store/src/lib.rs", true)],
        &[],
        &[],
    )];
    let (facts, entries) = facts_of(&without, &[("store/src/lib.rs", code)]);
    assert!(facts.is_empty() && entries.is_empty());
    assert_eq!(StoreKind::R2.to_string(), "r2");
}

#[test]
fn a_test_module_and_a_file_with_a_syntax_error_give_no_relation() {
    let crates = vec![
        a_crate(
            "app",
            vec![target("app", "app/src/lib.rs", true)],
            &[],
            &["core"],
        ),
        a_crate(
            "core",
            vec![target("core", "core/src/lib.rs", true)],
            &[],
            &[],
        ),
    ];
    let texts = [
        ("app/src/lib.rs", "#[cfg(test)]\nmod tests;\nmod broken;\n"),
        ("app/src/tests.rs", "use core::x;\n"),
        ("app/src/broken.rs", "use core::y;\nfn (\n"),
        ("core/src/lib.rs", "\n"),
    ];
    let (facts, _) = facts_of(&crates, &texts);
    assert!(facts.is_empty(), "{facts:?}");
}

#[test]
fn a_module_inside_a_body_has_its_own_alias_table() {
    let crates = vec![a_crate(
        "app",
        vec![target("app", "app/src/lib.rs", true)],
        &[],
        &[],
    )];
    let texts = [
        ("app/src/lib.rs", "mod api;\nmod jobs;\nmod model;\n"),
        (
            "app/src/api.rs",
            "use crate::jobs as j;\nfn f() {\n    mod local {\n        use crate::model as m;\n        fn g() { j::run(); }\n    }\n    j::start();\n    m::x();\n}\n",
        ),
        ("app/src/jobs.rs", "\n"),
        ("app/src/model.rs", "\n"),
    ];
    let (facts, _) = facts_of(&crates, &texts);
    assert_eq!(
        facts,
        vec![
            "module:app::api module:app::jobs use-line app/src/api.rs:1",
            "module:app::api module:app::jobs path app/src/api.rs:7",
            "module:app::api module:app::model use-line app/src/api.rs:4",
        ]
    );
}

#[test]
fn deep_modules_with_many_paths_finish_fast() {
    let depth = 3_000;
    let mut text = String::from("pub mod z {}\n");
    text.push_str(&"pub mod a {\n".repeat(depth));
    text.push_str("fn f() {\n");
    text.push_str(&"crate::z::f();\n".repeat(10_000));
    text.push_str("}\n");
    text.push_str(&"}\n".repeat(depth));
    let crates = vec![a_crate(
        "app",
        vec![target("app", "app/src/lib.rs", true)],
        &[],
        &[],
    )];
    let started = std::time::Instant::now();
    let found = ikarita_model::on_large_stack("test", crate::stack::STACK, move || {
        facts_of(&crates, &[("app/src/lib.rs", text.as_str())]).0
    })
    .expect("the thread starts");
    let took = started.elapsed();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].ends_with("module:app::z path app/src/lib.rs:3003"));
    // Measured: 0.6 s in a debug build, with the parse. The limit is
    // generous, so that a slow computer never fails it.
    assert!(took < std::time::Duration::from_secs(10), "{took:?}");
}
