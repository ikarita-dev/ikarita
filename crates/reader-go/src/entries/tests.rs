use ikarita_model::{Folder, Kind, NotLookedFor, PartFact, Place, StableName};

use super::entries;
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
    }
}

fn package(folder: &str, imports: &[&str], broken: &[&str], second: &[&str]) -> ReadPackage {
    let folder = Folder::new(folder).expect("folder");
    let mut part = PartFact::new(
        StableName::of_go_package(&folder),
        Kind::GoPackage,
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
                line: 3,
            })
            .collect(),
        doc: None,
    };
    let texts = |items: &[&str]| items.iter().map(|item| (*item).to_owned()).collect();
    ReadPackage {
        part,
        import_path: String::new(),
        content: vec![("x.go".to_owned(), file)],
        broken: texts(broken),
        second: texts(second),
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
        ]
    );
}
