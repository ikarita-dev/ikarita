use ikarita_model::{Folder, NotLookedFor, PartFact, Place, StableName};

use super::{OVER_A_LIMIT, SYNTAX_ERROR, entries, not_looked_for_texts};
use crate::modules::Module;
use crate::package::ReadPackage;
use crate::parse::{GoFile, Import};

fn module(folder: &str) -> Module {
    let folder = Folder::new(folder).expect("folder");
    Module {
        go_mod: "go.mod".to_owned(),
        name: StableName::of_go_module(&folder),
        folder,
        path: "example.com/m".to_owned(),
        packages: Vec::new(),
        from_files: None,
    }
}

fn package(folder: &str, imports: &[&str], broken: &[&str], second: &[&str]) -> ReadPackage {
    let folder = Folder::new(folder).expect("folder");
    let mut part = PartFact::new(
        StableName::of_go_package(&folder),
        &crate::kinds::GO_PACKAGE,
        ".",
        Place::file("x.go"),
    );
    part.folder = Some(folder);
    let file = GoFile {
        package: "x".to_owned(),
        imports: imports
            .iter()
            .map(|path| Import {
                path: Some((*path).to_owned()),
                name: None,
                line: 3,
            })
            .collect(),
        doc: None,
        variables: Vec::new(),
        addresses: Vec::new(),
        host_dynamic: None,
        folders: crate::folders::GoFolders::default(),
    };
    let texts = |items: &[&str]| items.iter().map(|item| (*item).to_owned()).collect();
    ReadPackage {
        part,
        import_path: String::new(),
        content: vec![("x.go".to_owned(), file)],
        broken: texts(broken),
        refused: Vec::new(),
        second: texts(second),
        pattern_entries: Vec::new(),
    }
}

fn texts(list: &[NotLookedFor]) -> Vec<(String, Option<String>)> {
    let mut list: Vec<(String, Option<String>)> = list
        .iter()
        .map(|entry| {
            (
                entry.text.clone(),
                entry.place.as_ref().map(|place| place.path.clone()),
            )
        })
        .collect();
    list.sort();
    list
}

#[test]
fn no_go_module_gives_no_entry() {
    assert!(entries(&[], &[], &[]).is_empty());
}

#[test]
fn each_case_gives_its_entry() {
    let files: Vec<String> = [
        "a/_skip.go",
        "a/x_darwin.go",
        "a/y_darwin.go",
        "b/b.go",
        "b/b2.go",
        "c/c_test.go",
        "go.mod",
        "vendor/v/v.go",
        "x.go",
    ]
    .iter()
    .map(|path| (*path).to_owned())
    .collect();
    let packages = [
        package(".", &["github.com/go-chi/chi/v5"], &[], &[]),
        package("b", &["github.com/spf13/cobra"], &["b/b.go"], &["b/b2.go"]),
    ];
    let found = entries(&files, &[module(".")], &packages);
    let owned = |text: &str, path: Option<&str>| (text.to_owned(), path.map(str::to_owned));
    assert_eq!(
        texts(&found),
        [
            owned(
                "Go code that build constraints exclude for linux/amd64",
                None
            ),
            owned(
                "Go code that build constraints exclude for linux/amd64",
                Some("a/x_darwin.go")
            ),
            owned(
                "Go files with a second package name in one folder",
                Some("b/b2.go")
            ),
            owned(
                "Go imports that a replace directive sends to a different module",
                None
            ),
            owned(
                "chi routes in a router that Mount or Route gets from a variable or a function",
                None
            ),
            owned("cobra command trees across Go packages", None),
            owned("files with a syntax error", Some("b/b.go")),
            owned(
                "net/http routes on a mux that the map does not know by its type or its constructor",
                None
            ),
            owned(
                "static folders of Go code in a library other than net/http, Gin, Echo and Fiber",
                None
            ),
        ]
    );
}

#[test]
fn a_folder_that_go_refuses_gives_its_own_entry_and_not_the_entry_of_build_constraints() {
    let files: Vec<String> = ["go.mod", "sp ace/a.go", "sp ace/a_test.go", "x.go"]
        .iter()
        .map(|path| (*path).to_owned())
        .collect();
    let mut root = module(".");
    root.packages.push(crate::modules::Package {
        folder: Folder::new("sp ace").expect("folder"),
        short: "sp ace".to_owned(),
        import_path: "example.com/m/sp ace".to_owned(),
        name: String::new(),
        built: Vec::new(),
        other: Vec::new(),
        tests: Vec::new(),
        refused: true,
    });
    let packages = [package(".", &[], &[], &[])];
    let found = entries(&files, &[root], &packages);
    let placed: Vec<(String, Option<String>)> = texts(&found)
        .into_iter()
        .filter(|(_, place)| place.is_some())
        .collect();
    assert_eq!(
        placed,
        [(
            "Go folders that go refuses as packages".to_owned(),
            Some("sp ace/a.go".to_owned())
        )]
    );
}

#[test]
fn a_file_that_a_limit_refuses_gives_its_own_entry() {
    // Second audit, item 3: not the entry of a syntax error.
    let mut big = package("c", &[], &["c/broken.go"], &[]);
    big.refused = vec!["c/big.go".to_owned()];
    let list = entries(&[], &[module(".")], &[big]);
    let found = texts(&list);
    let place = |path: &str| Some(path.to_owned());
    assert!(found.contains(&(OVER_A_LIMIT.to_owned(), place("c/big.go"))));
    assert!(found.contains(&(SYNTAX_ERROR.to_owned(), place("c/broken.go"))));
    assert!(!found.contains(&(SYNTAX_ERROR.to_owned(), place("c/big.go"))));
    assert!(not_looked_for_texts().contains(&OVER_A_LIMIT.to_owned()));
}
