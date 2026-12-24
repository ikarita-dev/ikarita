use ikarita_model::{FactKind, NotLookedFor, PartFact, Place, StableName, UsesFact, UsesTarget};

use super::{AMBIGUOUS, relations};
use crate::package::ReadPackage;
use crate::parse::{GoFile, Import};

fn package(name: &str, import_path: &str, files: &[(&str, &[(&str, u32)])]) -> ReadPackage {
    let content = files
        .iter()
        .map(|(path, imports)| {
            let imports = imports
                .iter()
                .map(|(path, line)| Import {
                    path: Some((*path).to_owned()),
                    name: None,
                    line: *line,
                })
                .collect();
            let file = GoFile {
                package: "x".to_owned(),
                imports,
                doc: None,
                variables: Vec::new(),
                addresses: Vec::new(),
                host_dynamic: None,
                folders: crate::folders::GoFolders::default(),
                outline: crate::request::Outline::default(),
            };
            ((*path).to_owned(), file)
        })
        .collect();
    ReadPackage {
        part: PartFact::new(
            StableName::from_text(name),
            &crate::kinds::GO_PACKAGE,
            ".",
            Place::file("x.go"),
        ),
        import_path: import_path.to_owned(),
        content,
        broken: Vec::new(),
        refused: Vec::new(),
        second: Vec::new(),
        pattern_entries: Vec::new(),
    }
}

fn uses(from: &str, to: &str, path: &str, line: u32) -> UsesFact {
    UsesFact {
        from: StableName::from_text(from),
        target: UsesTarget::Part(StableName::from_text(to)),
        fact: FactKind::GoImport,
        name: None,
        place: Place::line(path, line),
    }
}

#[test]
fn an_import_of_a_package_of_the_repository_is_one_fact_for_each_file_with_the_lowest_line() {
    let packages = [
        package(
            "go-package:.",
            "example.com/m",
            &[
                (
                    "a.go",
                    &[
                        ("fmt", 3),
                        ("example.com/m/b", 9),
                        ("example.com/m/b", 5),
                        ("C", 4),
                        ("example.com/m", 6),
                        ("example.com/other", 7),
                    ],
                ),
                ("z.go", &[("example.com/m/b", 2)]),
            ],
        ),
        package("go-package:b", "example.com/m/b", &[]),
    ];
    let (facts, entries) = relations(&packages);
    assert_eq!(
        facts,
        [
            uses("go-package:.", "go-package:b", "a.go", 5),
            uses("go-package:.", "go-package:b", "z.go", 2),
        ]
    );
    assert!(entries.is_empty());
}

#[test]
fn an_ambiguous_path_gives_no_relation_and_one_entry_for_each_import() {
    let packages = [
        package(
            "go-package:.",
            "example.com/m",
            &[(
                "a.go",
                &[("example.com/shared", 4), ("example.com/shared", 8)],
            )],
        ),
        package("go-package:dup/a", "example.com/shared", &[]),
        package("go-package:dup/b", "example.com/shared", &[]),
    ];
    let (facts, entries) = relations(&packages);
    assert!(facts.is_empty());
    let entry = |line| NotLookedFor {
        text: AMBIGUOUS.to_owned(),
        place: Some(Place::line("a.go", line)),
    };
    assert_eq!(entries, [entry(4), entry(8)]);
}
