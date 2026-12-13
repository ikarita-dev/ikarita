//! The join by a shared name (07e), with facts made in the test.

use ikarita_model::{
    FactKind, Facts, Kind, NotLookedFor, PartFact, PartSharedName, Place, ReaderId, SharedName,
    SharedNameType, StoreKind, UsesFact, UsesTarget,
};

use super::{NO_DATA_STORE, joined_uses};
use crate::run::ReaderFacts;
use crate::tests::{folder, name, part};

fn code_part(stable: &str, kind: Kind, own: &str, parent: Option<&str>) -> PartFact {
    let mut made = part(stable, kind, &format!("{own}/Cargo.toml"));
    made.folder = Some(folder(own));
    made.parent = parent.map(name);
    made
}

fn store(stable: &str, kind: Kind, shared: &[(&str, &str, u32)]) -> PartFact {
    let mut made = part(stable, kind, shared[0].1);
    let store_kind = kind.store_kind().expect("a data store");
    made.shared_names = shared
        .iter()
        .map(|(binding, path, line)| PartSharedName {
            name_type: SharedNameType::Binding,
            kind: store_kind,
            name: (*binding).to_owned(),
            place: Place::line(path, *line),
        })
        .collect();
    made
}

fn dependency(from: &str, to: &str) -> UsesFact {
    UsesFact {
        from: name(from),
        target: UsesTarget::Part(name(to)),
        fact: FactKind::CargoDependency,
        place: Place::line("Cargo.toml", 1),
    }
}

fn binding(from: &str, kind: StoreKind, binding: &str, path: &str) -> UsesFact {
    UsesFact {
        from: name(from),
        target: UsesTarget::Shared(SharedName {
            name_type: SharedNameType::Binding,
            kind,
            name: binding.to_owned(),
        }),
        fact: FactKind::Binding,
        place: Place::line(path, 3),
    }
}

/// Each joined fact as `from to name path`, and the entries of the join.
fn join(rust: Facts, wrangler: Facts) -> (Vec<String>, Vec<NotLookedFor>) {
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
    let (uses, entries) = joined_uses(&all);
    let lines = uses
        .iter()
        .filter(|fact| fact.fact == FactKind::Binding)
        .map(|fact| {
            format!(
                "{} {} {} {}",
                fact.from,
                fact.to,
                fact.name.as_deref().unwrap_or("-"),
                fact.place.path
            )
        })
        .collect();
    (lines, entries)
}

/// The facts of `mixed-binding-join` (07e, "Examples").
fn mixed() -> (Facts, Facts) {
    let rust = Facts {
        parts: vec![
            code_part("crate:a", Kind::Crate, "workers/a", None),
            code_part("crate:b", Kind::Crate, "workers/b", None),
            code_part("crate:shared-a", Kind::Crate, "crates/shared-a", None),
            code_part(
                "module:shared-a::db",
                Kind::Module,
                "crates/shared-a/src/db",
                Some("crate:shared-a"),
            ),
            code_part("crate:shared-both", Kind::Crate, "crates/shared-both", None),
            code_part("crate:lonely", Kind::Crate, "crates/lonely", None),
        ],
        uses: vec![
            dependency("crate:a", "crate:shared-a"),
            dependency("crate:a", "crate:shared-both"),
            dependency("crate:b", "crate:shared-both"),
            binding("crate:a", StoreKind::D1, "DB", "workers/a/src/lib.rs"),
            binding(
                "module:shared-a::db",
                StoreKind::D1,
                "DB",
                "crates/shared-a/src/db.rs",
            ),
            binding(
                "crate:shared-both",
                StoreKind::D1,
                "DB",
                "crates/shared-both/src/lib.rs",
            ),
            binding(
                "crate:lonely",
                StoreKind::D1,
                "DB",
                "crates/lonely/src/lib.rs",
            ),
            binding(
                "crate:a",
                StoreKind::D1,
                "NOT_BOUND",
                "workers/a/src/lib.rs",
            ),
            // The same name of a different kind is no candidate.
            binding("crate:b", StoreKind::R2, "DB", "workers/b/src/lib.rs"),
        ],
        ..Facts::default()
    };
    let wrangler = Facts {
        parts: vec![
            store("d1:db-a", Kind::D1, &[("DB", "workers/a/wrangler.toml", 5)]),
            store("d1:db-b", Kind::D1, &[("DB", "workers/b/wrangler.toml", 5)]),
        ],
        ..Facts::default()
    };
    (rust, wrangler)
}

#[test]
fn the_join_by_folder_of_mixed_binding_join() {
    let (rust, wrangler) = mixed();
    let (lines, entries) = join(rust, wrangler);
    assert_eq!(
        lines,
        [
            "crate:a d1:db-a DB workers/a/src/lib.rs",
            "module:shared-a::db d1:db-a DB crates/shared-a/src/db.rs",
            "crate:shared-both d1:db-a DB crates/shared-both/src/lib.rs",
            "crate:shared-both d1:db-b DB crates/shared-both/src/lib.rs",
            "crate:lonely d1:db-a DB crates/lonely/src/lib.rs",
            "crate:lonely d1:db-b DB crates/lonely/src/lib.rs",
        ]
    );
    let entry = |path: &str| NotLookedFor {
        text: NO_DATA_STORE.to_owned(),
        place: Some(Place::line(path, 3)),
    };
    assert_eq!(
        entries,
        [entry("workers/a/src/lib.rs"), entry("workers/b/src/lib.rs")]
    );
}

#[test]
fn two_candidates_of_one_folder_give_two_relations_and_one_part_gives_one() {
    // wrangler-env-cross: the top level of A binds `DB` to `d1:db-a`, and
    // its environment to `d1:db-b`, which Worker B declares.
    let rust = Facts {
        parts: vec![code_part("crate:a", Kind::Crate, "workers/a", None)],
        uses: vec![binding(
            "crate:a",
            StoreKind::D1,
            "DB",
            "workers/a/src/lib.rs",
        )],
        ..Facts::default()
    };
    let wrangler = Facts {
        parts: vec![
            store(
                "d1:db-a",
                Kind::D1,
                &[
                    ("DB", "workers/a/wrangler.toml", 3),
                    ("DB", "workers/a/wrangler.toml", 9),
                ],
            ),
            store(
                "d1:db-b",
                Kind::D1,
                &[
                    ("DB", "workers/a/wrangler.toml", 12),
                    ("DB", "workers/b/wrangler.toml", 3),
                ],
            ),
        ],
        ..Facts::default()
    };
    let (lines, entries) = join(rust, wrangler);
    assert_eq!(
        lines,
        [
            "crate:a d1:db-a DB workers/a/src/lib.rs",
            "crate:a d1:db-b DB workers/a/src/lib.rs",
        ]
    );
    assert!(entries.is_empty());
}

#[test]
fn the_deepest_wrangler_folder_at_or_above_the_crate_wins() {
    let rust = Facts {
        parts: vec![
            code_part("crate:inner", Kind::Crate, "apps/web/inner", None),
            code_part("crate:apps-webx", Kind::Crate, "apps/webx", None),
        ],
        uses: vec![
            binding(
                "crate:inner",
                StoreKind::Kv,
                "CACHE",
                "apps/web/inner/src/lib.rs",
            ),
            binding(
                "crate:apps-webx",
                StoreKind::Kv,
                "CACHE",
                "apps/webx/src/lib.rs",
            ),
        ],
        ..Facts::default()
    };
    let wrangler = Facts {
        parts: vec![
            store("kv:CACHE@.", Kind::Kv, &[("CACHE", "wrangler.toml", 1)]),
            store(
                "kv:CACHE@apps/web",
                Kind::Kv,
                &[("CACHE", "apps/web/wrangler.toml", 1)],
            ),
        ],
        ..Facts::default()
    };
    let (lines, _) = join(rust, wrangler);
    // `apps/web` is not above `apps/webx`: the root folder is.
    assert_eq!(
        lines,
        [
            "crate:inner kv:CACHE@apps/web CACHE apps/web/inner/src/lib.rs",
            "crate:apps-webx kv:CACHE@. CACHE apps/webx/src/lib.rs",
        ]
    );
}

#[test]
fn a_cycle_of_cargo_dependencies_ends() {
    let rust = Facts {
        parts: vec![
            code_part("crate:x", Kind::Crate, "x", None),
            code_part("crate:y", Kind::Crate, "y", None),
        ],
        uses: vec![
            dependency("crate:x", "crate:y"),
            dependency("crate:y", "crate:x"),
            binding("crate:x", StoreKind::D1, "DB", "x/src/lib.rs"),
        ],
        ..Facts::default()
    };
    let wrangler = Facts {
        parts: vec![store("d1:db", Kind::D1, &[("DB", "y/wrangler.toml", 1)])],
        ..Facts::default()
    };
    assert_eq!(join(rust, wrangler).0, ["crate:x d1:db DB x/src/lib.rs"]);
}

#[test]
fn five_hundred_workers_that_use_one_library_join_one_time_for_each_name() {
    let mut parts = vec![code_part("crate:lib", Kind::Crate, "crates/lib", None)];
    let mut uses = Vec::new();
    let mut stores = Vec::new();
    for n in 0..500 {
        let worker = format!("crate:w{n}");
        parts.push(code_part(
            &worker,
            Kind::Crate,
            &format!("workers/w{n}"),
            None,
        ));
        uses.push(dependency(&worker, "crate:lib"));
        stores.push(store(
            &format!("d1:db-{n}"),
            Kind::D1,
            &[("DB", &format!("workers/w{n}/wrangler.toml"), 1)],
        ));
    }
    for line in 0..200 {
        let mut fact = binding("crate:lib", StoreKind::D1, "DB", "crates/lib/src/lib.rs");
        fact.place = Place::line("crates/lib/src/lib.rs", line + 1);
        uses.push(fact);
    }
    let rust = Facts {
        parts,
        uses,
        ..Facts::default()
    };
    let wrangler = Facts {
        parts: stores,
        ..Facts::default()
    };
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
    let (joined, entries) = joined_uses(&all);
    let bindings = joined
        .iter()
        .filter(|fact| fact.fact == FactKind::Binding)
        .count();
    assert_eq!(bindings, 200 * 500);
    assert!(entries.is_empty());
    assert_eq!(super::TARGETS_COMPUTED.with(std::cell::Cell::get), 1);
}
