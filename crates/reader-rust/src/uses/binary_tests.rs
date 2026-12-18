//! The binary part of each `bin` target of a crate with a library (D366)
//! and the facts of its root file (D367).

use std::collections::BTreeSet;

use ikarita_model::{CrateKey, Facts, UsesTarget};

use super::code_facts;
use super::tests::{a_crate, target};
use crate::crates::Crate;
use crate::parts::{CrateCode, TreeFiles, add_crate};
use crate::source::Sources;

/// The parts (name, label, parent, own files, description) and the facts
/// (from, to) of the crates.
fn read(crates: &[Crate], texts: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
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
    let (uses, _, _) = code_facts(crates, &codes, &facts.parts);
    let parts = facts
        .parts
        .iter()
        .map(|part| {
            let parent = part.parent.as_ref().map(ToString::to_string);
            let description = part.doc_comment.as_ref().map(|text| text.text.clone());
            format!(
                "{} {} {} {:?} {:?} {}",
                part.name,
                part.kind,
                part.label,
                parent,
                part.own_files,
                description.unwrap_or_default()
            )
        })
        .collect();
    let uses = uses
        .iter()
        .filter_map(|fact| match &fact.target {
            UsesTarget::Part(to) => Some(format!("{} {to}", fact.from)),
            UsesTarget::Shared(_) => None,
        })
        .collect();
    (parts, uses)
}

const LIB: &str = "pub mod server;\npub mod store;\npub fn run() {}\n";
const MAIN: &str = "//! Starts the tool.\nmod args;\nuse tool::server;\nfn main() {\n    tool::store::open();\n    args::parse();\n    tool::run();\n}\n";
const REPAIR: &str = "use tool::store;\nfn main() {}\n";

fn tool(targets: Vec<crate::crates::CrateTarget>) -> Vec<Crate> {
    vec![a_crate("tool", targets, &[], &[])]
}

#[test]
fn each_binary_of_a_crate_with_a_library_is_a_part_with_its_lines() {
    let crates = tool(vec![
        target("tool", "tool/src/lib.rs", true),
        target("repair", "tool/src/bin/repair.rs", false),
        target("tool", "tool/src/main.rs", false),
    ]);
    let (parts, uses) = read(
        &crates,
        &[
            ("tool/src/lib.rs", LIB),
            ("tool/src/server.rs", ""),
            ("tool/src/store.rs", ""),
            ("tool/src/main.rs", MAIN),
            ("tool/src/args.rs", ""),
            ("tool/src/bin/repair.rs", REPAIR),
        ],
    );
    assert_eq!(
        parts,
        vec![
            "crate:tool crate tool None [\"tool/src/lib.rs\"] ",
            "binary:tool/src/bin/repair.rs binary repair Some(\"crate:tool\") [\"tool/src/bin/repair.rs\"] ",
            "binary:tool/src/main.rs binary tool Some(\"crate:tool\") [\"tool/src/main.rs\"] Starts the tool.",
            "module:tool::server module server Some(\"crate:tool\") [\"tool/src/server.rs\"] ",
            "module:tool::store module store Some(\"crate:tool\") [\"tool/src/store.rs\"] ",
            "module:tool::args module args Some(\"crate:tool\") [\"tool/src/args.rs\"] ",
        ]
    );
    // `tool::run()` names the root of the library: the crate, which
    // contains the binary, so no line.
    assert_eq!(
        uses,
        vec![
            "binary:tool/src/bin/repair.rs module:tool::store",
            "binary:tool/src/main.rs module:tool::args",
            "binary:tool/src/main.rs module:tool::server",
            "binary:tool/src/main.rs module:tool::store",
        ]
    );
}

#[test]
fn a_crate_with_no_library_is_the_binary_itself() {
    let crates = tool(vec![target("tool", "tool/src/main.rs", false)]);
    let (parts, uses) = read(
        &crates,
        &[("tool/src/main.rs", MAIN), ("tool/src/args.rs", "")],
    );
    assert_eq!(
        parts,
        vec![
            "crate:tool crate tool None [\"tool/src/main.rs\"] Starts the tool.",
            "module:tool::args module args Some(\"crate:tool\") [\"tool/src/args.rs\"] ",
        ]
    );
    assert!(uses.is_empty());
}

#[test]
fn a_module_of_the_library_and_a_binary_is_one_part_with_the_crate_as_parent() {
    let crates = tool(vec![
        target("tool", "tool/src/lib.rs", true),
        target("shop-migrate", "tool/src/bin/shop-migrate.rs", false),
    ]);
    let (parts, uses) = read(
        &crates,
        &[
            ("tool/src/lib.rs", "pub mod cli;\n"),
            ("tool/src/cli.rs", ""),
            (
                "tool/src/bin/shop-migrate.rs",
                "#[path = \"../cli.rs\"]\nmod cli;\nfn main() { cli::x(); }\n",
            ),
        ],
    );
    assert_eq!(
        parts,
        vec![
            "crate:tool crate tool None [\"tool/src/lib.rs\"] ",
            "binary:tool/src/bin/shop-migrate.rs binary shop-migrate Some(\"crate:tool\") [\"tool/src/bin/shop-migrate.rs\"] ",
            "module:tool::cli module cli Some(\"crate:tool\") [\"tool/src/cli.rs\"] ",
        ]
    );
    assert_eq!(
        uses,
        vec!["binary:tool/src/bin/shop-migrate.rs module:tool::cli"]
    );
}

#[test]
fn two_bin_targets_with_one_root_file_give_one_binary_part() {
    let crates = tool(vec![
        target("tool", "tool/src/lib.rs", true),
        target("a", "tool/src/main.rs", false),
        target("b", "tool/src/main.rs", false),
    ]);
    let (parts, _) = read(
        &crates,
        &[
            ("tool/src/lib.rs", ""),
            ("tool/src/main.rs", "fn main() {}\n"),
        ],
    );
    let binaries: Vec<&String> = parts
        .iter()
        .filter(|part| part.starts_with("binary:"))
        .collect();
    assert_eq!(binaries.len(), 1, "{parts:?}");
    assert!(binaries[0].contains(" binary a "));
}
