//! Trees of Rust and of Go files (04a, 05a): each file of about 5 KB is a module or a package that uses the next one.

use crate::count;
use crate::harness::TestRepo;

/// One crate with a module for each file.
pub fn write_rust(repo: &TestRepo, all: usize) {
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"large\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write(
        "Cargo.lock",
        "version = 3\n\n[[package]]\nname = \"large\"\nversion = \"0.1.0\"\n",
    );
    let modules: String = (0..all).map(|n| format!("pub mod m{n};\n")).collect();
    repo.write("src/lib.rs", &format!("//! A large crate.\n\n{modules}"));
    let functions: String = (0..45)
        .map(|k| {
            format!("/// The step {k}.\npub fn step{k}(value: &str) -> String {{\n    format!(\"{{value}} a text {k}\")\n}}\n\n")
        })
        .collect();
    for n in 0..all {
        let next = (n + 1) % all;
        repo.write(
            &format!("src/m{n}.rs"),
            &format!("//! The item {n}.\n\nuse crate::m{next}::Item{next};\n\npub struct Item{n}(pub Box<Item{next}>);\n\n{functions}"),
        );
    }
}

pub fn check_rust(map: &str, all: usize) {
    assert_eq!(count(map, "\"kind\":\"module\""), all, "each module");
    assert_eq!(count(map, "\"use-line\""), all, "each use line");
}

/// One module with a package for each file. A package of Go cannot use
/// itself through others, so the last one uses none.
pub fn write_go(repo: &TestRepo, all: usize) {
    repo.write("go.mod", "module example.com/large\n\ngo 1.21\n");
    let functions: String = (0..45)
        .map(|k| {
            format!("// Step{k} is the step {k}.\nfunc Step{k}(value string) string {{\n\treturn value + \" a text {k}\"\n}}\n\n")
        })
        .collect();
    for n in 0..all {
        let next = n + 1;
        let (import, used) = if next < all {
            (
                format!("import \"example.com/large/p{next}\"\n\n"),
                format!("var next = p{next}.Name\n\n"),
            )
        } else {
            (String::new(), String::new())
        };
        repo.write(
            &format!("p{n}/p{n}.go"),
            &format!("// Package p{n} is the item {n}.\npackage p{n}\n\n{import}const Name = \"p{n}\"\n\n{used}{functions}"),
        );
    }
}

pub fn check_go(map: &str, all: usize) {
    assert_eq!(count(map, "\"kind\":\"go-package\""), all, "each package");
    assert_eq!(count(map, "\"go-import\""), all - 1, "each import");
}
