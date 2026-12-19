//! The parse child through the commands (03e, "The parse child"; D163):
//! a file whose child stops is a file that a limit refuses, and the map
//! goes on; a file over the budget of paths has its own entry (04c).

use std::ffi::OsString;
use std::process::Stdio;

use super::harness::{BINARY, TestRepo};

const REFUSED: &str = "files too large or too deeply nested to read";

/// The README of the map after `map` with the variable of the tests.
fn map_with_test(repo: &TestRepo, act: &str) -> String {
    let value = OsString::from(act);
    let ran = repo.run_with(&["map"], &[(&ikarita_exec::test_variable(), &value)]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    repo.read("docs/ikarita/README.md")
}

/// The lines of the entry with this text in the README of the map.
fn entry_lines(readme: &str, text: &str) -> Vec<String> {
    let mut lines = readme
        .lines()
        .skip_while(|line| *line != format!("- {text}"));
    lines.next();
    lines
        .take_while(|line| line.starts_with("  "))
        .map(|line| line.trim().to_owned())
        .collect()
}

fn rust_repo() -> TestRepo {
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("src/lib.rs", "//! The crate.\nmod good;\nmod bad;\n");
    repo.write("src/good.rs", "//! Good.\npub fn f() {}\n");
    repo.write("src/bad.rs", "//! Bad.\npub fn g() {}\n");
    repo.commit_all();
    repo
}

fn refused_rust_file(act: &str) {
    let repo = rust_repo();
    let readme = map_with_test(&repo, act);
    assert_eq!(
        entry_lines(&readme, REFUSED),
        ["- [`src/bad.rs`](../../src/bad.rs)"],
        "{readme}"
    );
    let good = repo.read("docs/ikarita/crate/a/good.md");
    assert!(good.contains("Good."), "{good}");
}

#[test]
fn a_rust_file_whose_child_stops_is_refused_and_the_map_goes_on() {
    refused_rust_file("abort:src/bad.rs");
}

#[cfg(target_os = "linux")]
#[test]
fn a_rust_file_whose_child_passes_the_memory_limit_is_refused() {
    refused_rust_file("memory:src/bad.rs");
}

#[test]
fn a_javascript_file_whose_child_stops_is_refused_and_the_map_goes_on() {
    let repo = TestRepo::new();
    repo.write(
        "package.json",
        r#"{ "name": "shop", "dependencies": { "react": "1" } }"#,
    );
    repo.write("src/good.ts", "// Good.\n\nimport \"./bad\";\n");
    repo.write("src/bad.ts", "// Bad.\n\nexport const b = 1;\n");
    repo.commit_all();
    let readme = map_with_test(&repo, r#"abort:"src/bad.ts""#);
    assert_eq!(
        entry_lines(&readme, REFUSED),
        ["- [`src/bad.ts`](../../src/bad.ts)"],
        "{readme}"
    );
    let good = repo.read("docs/ikarita/js-app/@root/src/good~2ets.md");
    assert!(good.contains("Good."), "{good}");
}

#[test]
fn a_go_file_whose_child_stops_is_refused_and_its_package_goes_on() {
    let repo = TestRepo::new();
    repo.write("go.mod", "module example.com/m\n\ngo 1.21\n");
    repo.write("a/a.go", "// Package a is good.\npackage a\n");
    repo.write("b/b.go", "// Package b is read.\npackage b\n");
    repo.write("b/c.go", "package b\n\nfunc C() {}\n");
    repo.commit_all();
    // The text is in a request only when the file is read, not when it is
    // already refused.
    let readme = map_with_test(&repo, r#"abort:["b/c.go",false]"#);
    assert_eq!(
        entry_lines(&readme, REFUSED),
        ["- [`b/c.go`](../../b/c.go)"],
        "{readme}"
    );
    let b = repo.read("docs/ikarita/go-module/@root/b.md");
    assert!(b.contains("Package b is read."), "{b}");
    let a = repo.read("docs/ikarita/go-module/@root/a.md");
    assert!(a.contains("Package a is good."), "{a}");
}

#[test]
fn a_ruby_file_whose_child_stops_in_a_request_of_many_files_costs_only_itself() {
    // The files of the models go to the child in one request (D490): the
    // request stops, each of its files is sent alone, and only the bad
    // file is refused.
    let repo = TestRepo::new();
    repo.write(
        "Gemfile",
        "source \"https://rubygems.org\"\ngem \"rails\"\n",
    );
    repo.write(
        "config/application.rb",
        "module Shop\n  class Application < Rails::Application\n  end\nend\n",
    );
    for name in ["a", "bad", "c", "d"] {
        repo.write(
            &format!("app/models/{name}.rb"),
            &format!(
                "# The model {name}.\nclass {} < ApplicationRecord\nend\n",
                name.to_uppercase()
            ),
        );
    }
    repo.commit_all();
    let readme = map_with_test(&repo, r#"abort:"app/models/bad.rb""#);
    assert_eq!(
        entry_lines(&readme, REFUSED),
        ["- [`app/models/bad.rb`](../../app/models/bad.rb)"],
        "{readme}"
    );
    for name in ["a", "c", "d"] {
        let page = repo.read(&format!(
            "docs/ikarita/ruby-app/@root/app/models/{name}~2erb.md"
        ));
        assert!(page.contains(&format!("The model {name}.")), "{page}");
    }
}

#[test]
fn a_rust_file_over_the_budget_of_paths_has_its_entry() {
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("src/lib.rs", "mod big;\nmod small;\n");
    let body: String = (0..=10_000).map(|at| format!("a{at}::b;\n")).collect();
    repo.write("src/big.rs", &format!("fn f() {{\n{body}}}\n"));
    repo.write("src/small.rs", "fn f() { a::b; }\n");
    repo.commit_all();
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let readme = repo.read("docs/ikarita/README.md");
    assert_eq!(
        entry_lines(&readme, "Rust files with paths over the limit of the map"),
        ["- [`src/big.rs`](../../src/big.rs)"],
        "{readme}"
    );
}

#[test]
fn the_child_writes_its_first_line_and_refuses_a_reader_with_no_parse() {
    let repo = TestRepo::new();
    let output = repo
        .command(&["__parse-child", "rust"])
        .stdin(Stdio::null())
        .output()
        .expect("the child runs");
    assert_eq!(output.status.code(), Some(0));
    let first = ikarita_exec::first_line(env!("CARGO_PKG_VERSION"));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{first}\n")
    );
    let output = std::process::Command::new(BINARY)
        .args(["__parse-child", "wrangler"])
        .stdin(Stdio::null())
        .output()
        .expect("the child runs");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}
