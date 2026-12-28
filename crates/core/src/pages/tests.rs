//! The tests of the pages on map data made in the test. The four pages of
//! `example-shop` that the spec gives are compared in the example tests.

use crate::reach::Reach;
use ikarita_model::{FactKind, Map};

use super::{MapFile, map_files, page_paths};
use crate::tests::maps::MapMaker;

/// The text of the map file at the path.
fn file(files: &[MapFile], path: &str) -> String {
    let file = files
        .iter()
        .find(|file| file.path == path)
        .unwrap_or_else(|| panic!("no map file {path}"));
    String::from_utf8(file.bytes.clone()).expect("UTF-8")
}

/// Two crates; `a` has the modules `a::x` and `a::y`, and `x` uses
/// `crate:b` by a `use` line, so the line `a` → `b` of level 1 has no
/// direct relation.
fn small() -> Map {
    MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .inside("crate:a", &["module:a::x", "module:a::y"])
        .uses("module:a::x", "crate:b", FactKind::UseLine)
        .uses("module:a::y", "module:a::x", FactKind::UseLine)
        .with("module:a::y", |part| part.description = None)
        .build()
}

#[test]
fn the_map_files_are_sorted_by_path_with_the_gitattributes() {
    let files = map_files(&small(), &Reach::default(), "1.2.3");
    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            ".gitattributes",
            ".gitignore",
            "README.md",
            "crate/a.md",
            "crate/a/x.md",
            "crate/a/y.md",
            "crate/b.md",
        ]
    );
    let name = ikarita_model::NAME;
    assert_eq!(
        file(&files, ".gitattributes"),
        format!(
            "# x-{name}-format: \"1\"\n# {name} writes each file of this folder. Do not edit them by hand.\n* text eol=lf merge={name}\n"
        )
    );
    // Each rule names what the tool writes: never the description files.
    assert!(file(&files, ".gitignore").ends_with(
        "\n!/.gitattributes\n!/.gitignore\n!/README.md\n!/crate/\n!/crate/**/\n!/crate/**/*.md\n"
    ));
    assert!(file(&files, "README.md").contains(&format!("\nx-{name}-version: \"1.2.3\"\n")));
    assert!(!file(&files, "crate/a.md").contains("version"));
}

#[test]
fn a_line_with_no_direct_relation_links_the_first_relation_behind_it() {
    let files = map_files(&small(), &Reach::default(), "0.0.0");
    let a = file(&files, "crate/a.md");
    assert!(
        a.contains(
            "## Uses\n\n- [crate `b`](b.md) · approximate · 1 relation of a part inside · [`module:a::x.rs:1`](../../../module%3Aa%3A%3Ax.rs#L1)\n\n## Used by\n\nNone.\n"
        ),
        "{a}"
    );
    let b = file(&files, "crate/b.md");
    assert!(
        b.contains("## Used by\n\n- [crate `a`](a.md) · approximate · 1 relation of a part inside"),
        "{b}"
    );
}

#[test]
fn one_part_with_no_description_has_the_singular() {
    let files = map_files(&small(), &Reach::default(), "0.0.0");
    let readme = file(&files, "README.md");
    assert!(
        readme.contains("\n1 of 4 parts has no description.\n"),
        "{readme}"
    );
    assert!(
        readme.contains(
            "\n- [module `a::y`](crate/a/y.md) · [`y.rs`](../../y.rs)\n\n## The top of the repository\n\nThe top of the repository has 2 parts and 1 relation.\n"
        ),
        "{readme}"
    );
    let a = file(&files, "crate/a.md");
    assert!(
        a.contains("This part has 2 parts inside, 1 related part outside and 2 relations."),
        "{a}"
    );
    let y = file(&files, "crate/a/y.md");
    assert!(
        y.contains("## What it does\n\nNo description yet.\n"),
        "{y}"
    );
    assert!(y.contains("description: \"No description yet.\""));
}

#[test]
fn an_indirect_part_has_the_singular() {
    let files = map_files(&small(), &Reach::default(), "0.0.0");
    let y = file(&files, "crate/a/y.md");
    assert!(
        y.contains("\n\nIndirect: 1 more part, through the parts above.\n"),
        "{y}"
    );
}

#[test]
fn the_neighbours_of_6_parts_are_not_drawn() {
    let users: Vec<String> = (1..=6).map(|n| format!("crate:u{n}")).collect();
    let mut maker = MapMaker::new().tops(&["crate:z"]);
    for user in &users {
        maker = maker
            .part(user, None)
            .uses(user, "crate:z", FactKind::CargoDependency);
    }
    let files = map_files(&maker.build(), &Reach::default(), "0.0.0");
    let z = file(&files, "crate/z.md");
    assert!(z.contains("This part has too many neighbours"), "{z}");
    let five = file(&files, "crate/u1.md");
    assert!(five.contains("```mermaid"), "{five}");
    // 7 boxes, 6 of them in one rank: level 1 is not drawn.
    let readme = file(&files, "README.md");
    assert!(readme.contains("The picture is too large"), "{readme}");
}

#[test]
fn the_paths_of_the_pages_are_by_part() {
    let paths = page_paths(&small());
    let texts: Vec<(&str, &str)> = paths
        .iter()
        .map(|(name, path)| (name.as_str(), path.as_str()))
        .collect();
    assert_eq!(
        texts,
        [
            ("crate:a", "crate/a.md"),
            ("crate:b", "crate/b.md"),
            ("module:a::x", "crate/a/x.md"),
            ("module:a::y", "crate/a/y.md"),
        ]
    );
}

#[test]
fn the_entry_point_of_a_deep_part_is_on_the_page_of_each_part_above() {
    // A chain of 64 modules; the deepest one has an entry point.
    let names: Vec<String> = (1..=64)
        .map(|depth| format!("module:a::{}", vec!["m"; depth].join("::")))
        .collect();
    let mut maker = MapMaker::new().tops(&["crate:a"]);
    let mut parent = "crate:a".to_owned();
    for name in &names {
        maker = maker.inside(&parent, &[name.as_str()]);
        parent.clone_from(name);
    }
    let map = maker
        .with(&parent, |part| {
            part.entry_points.push(ikarita_model::EntryPoint {
                page: None,
                interface: ikarita_model::Interface::Rest,
                label: "GET /deep".to_owned(),
                pattern: "axum-route".to_owned(),
                place: ikarita_model::Place::line("src/lib.rs", 9),
            });
        })
        .build();
    let files = map_files(&map, &Reach::default(), "0.0.0");
    let paths = page_paths(&map);
    for (_, path) in &paths {
        let page = file(&files, path);
        assert!(page.contains("`GET /deep`"), "{path}");
    }
}

/// `## Used for` (22d, D322): each innermost part that uses the data
/// store, grouped by the path of its parent, with its description and
/// how the code reaches it; a part that holds a user is no row.
#[test]
fn the_page_of_a_data_store_says_what_uses_it_for() {
    let map = MapMaker::new()
        .tops(&["crate:a", "d1:db"])
        .inside("crate:a", &["module:a::x", "module:a::y"])
        .inside("module:a::x", &["module:a::x::z"])
        .uses("crate:a", "d1:db", FactKind::Binding)
        .uses("module:a::x::z", "d1:db", FactKind::Binding)
        .uses("module:a::y", "d1:db", FactKind::Binding)
        .with("module:a::y", |part| part.description = None)
        .build();
    let files = map_files(&map, &Reach::default(), "1.2.3");
    let page = file(&files, "data-store/d1-db.md");
    let section = page
        .split("## Used for\n\n")
        .nth(1)
        .and_then(|rest| rest.split("\n\n## ").next())
        .expect("a section Used for");
    assert_eq!(
        section,
        "`a ›`\n\n\
         - [module `a::y`](../crate/a/y.md): No description yet. Binding `B`.\n\n\
         `a › x ›`\n\n\
         - [module `a::x::z`](../crate/a/x/z.md): The part z. Binding `B`."
    );
    assert!(page.find("## Used for").unwrap() < page.find("## What it does").unwrap());
    assert!(!file(&files, "crate/a.md").contains("## Used for"));
}

#[test]
fn an_association_says_its_call_and_a_constant_its_word() {
    use super::words::relation_fact_word;
    // 27e, D444: the call of an association, not `constant`; D428 for a
    // constant name.
    assert_eq!(
        relation_fact_word(FactKind::Constant, Some("has_many :line_items")),
        "`has_many :line_items`"
    );
    assert_eq!(
        relation_fact_word(FactKind::Constant, Some("Billing::Refund")),
        "constant `Billing::Refund`"
    );
}
