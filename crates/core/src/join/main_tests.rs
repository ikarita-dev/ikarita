//! The Worker of a Wrangler file (07e step 4, D361): the App of its
//! `main`. The layouts of `24a`: issue #7, case D, case E, a file with no
//! `main`, an environment with its own `main`, a `main` with no App.

use ikarita_model::{Facts, Place, ReaderId, StoreKind, WorkerMainFact};

use super::joined_uses;
use super::tests::{binding, code_part, dependency, store};
use crate::run::ReaderFacts;
use crate::tests::kinds::{CRATE, D1, MODULE};

fn main_fact(file: &str, main: &str) -> WorkerMainFact {
    WorkerMainFact {
        file: file.to_owned(),
        main: main.to_owned(),
        place: Place::line(file, 2),
    }
}

/// Each joined binding as `from to`.
fn join(rust: Facts, wrangler: Facts, files: &[&str]) -> Vec<String> {
    let all = [
        ReaderFacts {
            reader: ReaderId::Rust,
            facts: rust,
        },
        ReaderFacts {
            reader: ReaderId::Wrangler,
            facts: wrangler,
        },
    ];
    let files: Vec<String> = files.iter().map(|path| (*path).to_owned()).collect();
    let (uses, _) = joined_uses(&all, &files);
    uses.iter()
        .filter(|fact| fact.fact == ikarita_model::FactKind::Binding)
        .map(|fact| format!("{} {}", fact.from, fact.to))
        .collect()
}

/// The layout of `wrangler-worker-main`: the root file of `app-worker`,
/// case E (`deploy/admin/`), case D (`crates/b` and its library
/// `crates/lib`), and `tools/wrangler.toml` with no `main`.
fn layout(mains: Vec<WorkerMainFact>) -> (Facts, Facts) {
    let rust = Facts {
        parts: vec![
            code_part("crate:app-worker", &CRATE, "crates/app-worker", None),
            code_part(
                "module:app-worker::items",
                &MODULE,
                "crates/app-worker/src/items",
                Some("crate:app-worker"),
            ),
            code_part("crate:admin-worker", &CRATE, "crates/admin-worker", None),
            code_part("crate:b", &CRATE, "crates/b", None),
            code_part("crate:lib", &CRATE, "crates/lib", None),
        ],
        uses: vec![
            dependency("crate:b", "crate:lib"),
            binding(
                "module:app-worker::items",
                StoreKind::D1,
                "DB",
                "crates/app-worker/src/items.rs",
            ),
            binding(
                "crate:admin-worker",
                StoreKind::D1,
                "DB",
                "crates/admin-worker/src/lib.rs",
            ),
            binding("crate:lib", StoreKind::D1, "DB", "crates/lib/src/lib.rs"),
        ],
        ..Facts::default()
    };
    let wrangler = Facts {
        parts: vec![
            store("d1:app", &D1, &[("DB", "wrangler.jsonc", 8)]),
            store("d1:admin", &D1, &[("DB", "deploy/admin/wrangler.jsonc", 6)]),
            store("d1:b-db", &D1, &[("DB", "crates/b/wrangler.toml", 5)]),
            store("d1:loose", &D1, &[("DB", "tools/wrangler.toml", 3)]),
        ],
        mains,
        ..Facts::default()
    };
    (rust, wrangler)
}

const FILES: [&str; 3] = [
    "crates/app-worker/src/items.rs",
    "crates/admin-worker/src/lib.rs",
    "crates/lib/src/lib.rs",
];

#[test]
fn each_wrangler_file_joins_the_app_of_its_main() {
    let (rust, wrangler) = layout(vec![
        main_fact("wrangler.jsonc", "crates/app-worker/build/index.js"),
        main_fact(
            "deploy/admin/wrangler.jsonc",
            "crates/admin-worker/build/index.js",
        ),
        main_fact("crates/b/wrangler.toml", "crates/b/build/worker/shim.mjs"),
    ]);
    assert_eq!(
        join(rust, wrangler, &FILES),
        [
            "module:app-worker::items d1:app",
            "crate:admin-worker d1:admin",
            "crate:lib d1:b-db",
        ]
    );
}

#[test]
fn with_no_main_the_folder_rule_gives_the_wrong_lines_of_today() {
    // The reproduction of case D and case E with alpha.9: only folders.
    let (rust, wrangler) = layout(Vec::new());
    assert_eq!(
        join(rust, wrangler, &FILES),
        [
            "module:app-worker::items d1:app",
            "crate:admin-worker d1:app",
            "crate:lib d1:app",
            "crate:lib d1:b-db",
        ]
    );
}

#[test]
fn an_environment_with_its_own_main_and_a_main_with_no_app() {
    // The environment `admin` of the root file runs `admin-worker`; the
    // known limit: both Workers get the candidates of the whole file.
    // `crates/b` names a `main` with no App above it: no Worker, so the
    // folder rule stays for its file.
    let (rust, wrangler) = layout(vec![
        main_fact("wrangler.jsonc", "crates/app-worker/build/index.js"),
        main_fact("wrangler.jsonc", "crates/admin-worker/build/index.js"),
        main_fact("crates/b/wrangler.toml", "outside/x.js"),
    ]);
    assert_eq!(
        join(rust, wrangler, &FILES),
        [
            "module:app-worker::items d1:app",
            "crate:admin-worker d1:app",
            "crate:lib d1:b-db",
        ]
    );
}

#[test]
fn a_main_in_the_tree_names_the_part_that_owns_it() {
    // A JavaScript Worker: `main` is a file of the tree that a part owns.
    let mut rust = Facts {
        parts: vec![code_part("crate:api", &CRATE, "api", None)],
        uses: vec![binding("crate:api", StoreKind::D1, "DB", "api/src/lib.rs")],
        ..Facts::default()
    };
    rust.parts[0].own_files = vec!["api/src/lib.rs".to_owned()];
    let wrangler = Facts {
        parts: vec![
            store("d1:one", &D1, &[("DB", "deploy/wrangler.toml", 3)]),
            store("d1:two", &D1, &[("DB", "other/wrangler.toml", 3)]),
        ],
        mains: vec![main_fact("deploy/wrangler.toml", "api/src/lib.rs")],
        ..Facts::default()
    };
    assert_eq!(
        join(rust, wrangler, &["api/src/lib.rs"]),
        ["crate:api d1:one"]
    );
}
