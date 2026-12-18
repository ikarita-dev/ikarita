use ikarita_model::NotLookedFor;

use crate::uses::NOT_LITERAL;
use crate::uses::tests::{a_crate, facts_of, target};

/// The binding facts and the lines of the entries of one Worker crate
/// `app` and a library `core` that it uses.
fn bindings(texts: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
    let crates = vec![
        a_crate(
            "app",
            vec![target("app", "app/src/lib.rs", true)],
            &["worker"],
            &["core"],
        ),
        a_crate(
            "core",
            vec![target("core", "core/src/lib.rs", true)],
            &[],
            &[],
        ),
    ];
    let (facts, entries) = facts_of(&crates, texts);
    let facts = facts
        .into_iter()
        .filter(|fact| fact.contains(" binding "))
        .collect();
    (facts, lines(&entries))
}

fn lines(entries: &[NotLookedFor]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| {
            assert_eq!(entry.text, NOT_LITERAL);
            let place = entry.place.as_ref().expect("a place");
            format!("{}:{}", place.path, place.line.unwrap_or(0))
        })
        .collect()
}

#[test]
fn a_constant_of_the_module_a_static_and_a_reference_join_as_a_literal() {
    let lib = "const DB_BINDING: &str = \"DB\";\nstatic JOBS: &'static str = r\"JOBS\";\nfn f(env: Env) {\n    env.d1(DB_BINDING);\n    env.queue(&JOBS);\n    env.kv(\"CACHE\");\n}\n";
    let (facts, entries) = bindings(&[("app/src/lib.rs", lib)]);
    assert_eq!(
        facts,
        vec![
            "crate:app d1:DB binding app/src/lib.rs:4",
            "crate:app kv:CACHE binding app/src/lib.rs:6",
            "crate:app queue:JOBS binding app/src/lib.rs:5",
        ]
    );
    assert!(entries.is_empty());
}

#[test]
fn a_constant_by_a_use_alias_super_crate_self_and_in_another_crate() {
    let lib = "mod config;\nmod files;\nmod cache;\nconst ROOT: &str = \"ROOT\";\nfn f(env: Env) {\n    env.d1(self::ROOT);\n    env.d1(core::names::OTHER);\n    env.d1(::core::names::OTHER);\n}\n";
    let config = "pub const FILES: &str = \"FILES\";\npub const CACHE: &str = \"CACHE\";\n";
    let files = "use crate::config::FILES;\nuse crate::config::CACHE as C;\nfn f(env: Env) {\n    env.bucket(FILES);\n    env.kv(C);\n}\n";
    let cache = "fn f(env: Env) {\n    env.kv(super::config::CACHE);\n    env.kv(crate::config::CACHE);\n}\n";
    let names = "pub const OTHER: &str = \"OTHER\";\n";
    let (facts, entries) = bindings(&[
        ("app/src/lib.rs", lib),
        ("app/src/config.rs", config),
        ("app/src/files.rs", files),
        ("app/src/cache.rs", cache),
        ("core/src/lib.rs", "pub mod names;\n"),
        ("core/src/names.rs", names),
    ]);
    assert_eq!(
        facts,
        vec![
            "crate:app d1:OTHER binding app/src/lib.rs:7",
            "crate:app d1:ROOT binding app/src/lib.rs:6",
            "module:app::cache kv:CACHE binding app/src/cache.rs:2",
            "module:app::files kv:CACHE binding app/src/files.rs:5",
            "module:app::files r2:FILES binding app/src/files.rs:4",
        ]
    );
    assert!(entries.is_empty());
}

#[test]
fn each_other_argument_gives_the_entry_at_the_line_of_the_method() {
    let lib = "mod config;\npub use config::FILES as REEXPORTED;\n#[cfg(unix)]\nconst NAME: &str = \"A\";\n#[cfg(not(unix))]\nconst NAME: &str = \"B\";\nfn f(env: Env) {\n    env.d1(NAME);\n    env.d1(concat!(\"D\", \"B\"));\n    let name = \"DB\";\n    env.d1(name);\n    env.d1(crate::REEXPORTED);\n    env.d1(Self::DB);\n    env.d1(config::missing::DB);\n    env.d1(&String::from(\"DB\"));\n    env.d1(self.name);\n}\n#[cfg(test)]\nconst TESTED: &str = \"T\";\nfn g(env: Env) { env.d1(TESTED); }\n";
    let config = "pub const FILES: &str = \"FILES\";\n";
    let (facts, entries) = bindings(&[("app/src/lib.rs", lib), ("app/src/config.rs", config)]);
    assert!(facts.is_empty(), "{facts:?}");
    let expected: Vec<String> = [8, 9, 11, 12, 13, 14, 15, 16, 20]
        .iter()
        .map(|line| format!("app/src/lib.rs:{line}"))
        .collect();
    assert_eq!(entries, expected);
}

#[test]
fn a_constant_in_a_mod_inside_a_body_is_not_a_constant_of_the_module() {
    let lib =
        "fn f(env: Env) {\n    mod inner { pub const DB: &str = \"DB\"; }\n    env.d1(DB);\n}\n";
    let (facts, entries) = bindings(&[("app/src/lib.rs", lib)]);
    assert!(facts.is_empty());
    assert_eq!(entries, vec!["app/src/lib.rs:3"]);
}
