use super::*;

use crate::crates::PathDependency;

fn a_crate(folder: &str, dependencies: &[(&str, Option<&str>, &str)]) -> Crate {
    Crate {
        package: folder.to_owned(),
        manifest: format!("{folder}/Cargo.toml"),
        folder: folder.to_owned(),
        workspace_root: String::new(),
        description: None,
        targets: Vec::new(),
        other_files: Vec::new(),
        normal: BTreeSet::new(),
        path_dependencies: dependencies
            .iter()
            .map(|(name, rename, folder)| PathDependency {
                name: (*name).to_owned(),
                rename: rename.map(str::to_owned),
                folder: (*folder).to_owned(),
            })
            .collect(),
        catalog: Vec::new(),
    }
}

fn name(text: &str) -> StableName {
    StableName::of_crate(&ikarita_model::CrateKey::new(text))
}

#[test]
fn the_lowest_line_of_a_key_in_each_form_of_a_table_of_normal_dependencies() {
    let text = "[package]\nname = \"a\"\n\n[dev-dependencies]\nb = { path = \"../b\" }\n\n[target.'cfg(unix)'.dependencies]\nb = { path = \"../b\" }\n\n[dependencies.b]\npath = \"../b\"\n\n[dependencies]\nrenamed = { package = \"c\", path = \"../c\" }\n";
    let lines = key_lines(text);
    assert_eq!(lines.get("b"), Some(&8));
    assert_eq!(lines.get("renamed"), Some(&14));
    let dotted =
        key_lines("dependencies.b = { path = \"../b\" }\n[dependencies.c]\npath = \"x\"\n");
    assert_eq!(dotted.get("b"), Some(&1));
    assert_eq!(dotted.get("c"), Some(&2));
}

#[test]
fn a_path_dependency_on_a_crate_gives_one_fact_with_the_line_of_its_key() {
    let crates = vec![
        a_crate(
            "a",
            &[
                ("b", None, "b"),
                ("b", Some("bee"), "b"),
                ("c", None, "elsewhere"),
            ],
        ),
        a_crate("b", &[]),
    ];
    let names = vec![name("a"), name("b")];
    let read = |path: &str| {
        (path == "a/Cargo.toml").then(|| {
            "[package]\nname = \"a\"\n[dependencies]\nbee = { package = \"b\", path = \"../b\" }\n[target.x.dependencies]\nb = { path = \"../b\" }\n".to_owned()
        })
    };
    let facts = dependency_facts(&crates, &names, &read);
    assert_eq!(
        facts,
        vec![UsesFact {
            from: name("a"),
            target: UsesTarget::Part(name("b")),
            fact: FactKind::CargoDependency,
            name: None,
            place: Place::line("a/Cargo.toml", 4),
        }]
    );
}

#[test]
fn a_key_that_the_reader_does_not_find_has_a_null_line() {
    let crates = vec![a_crate("a", &[("b", None, "b")]), a_crate("b", &[])];
    let names = vec![name("a"), name("b")];
    let facts = dependency_facts(&crates, &names, &|_: &str| None);
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].place, Place::file("a/Cargo.toml"));
}

#[test]
fn a_path_dependency_on_a_copy_of_a_published_crate_gives_no_fact() {
    // A copy is not a crate (04a), so its folder is not the folder of a
    // crate B, and the dependency gives no relation (04c, rule 2).
    let crates = vec![a_crate(
        "app",
        &[("mail-kit", None, "reference/deps/mail-kit-0.3.1")],
    )];
    let names = vec![name("app")];
    let read = |_: &str| {
        Some(
            "[dependencies]\nmail-kit = { path = \"../reference/deps/mail-kit-0.3.1\" }\n"
                .to_owned(),
        )
    };
    assert!(dependency_facts(&crates, &names, &read).is_empty());
}
