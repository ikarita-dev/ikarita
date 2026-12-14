use super::*;
use crate::patterns::unit_of;

#[test]
fn the_local_name_of_an_import() {
    let unit = unit_of(&[(
        "a.go",
        "package a\n\nimport (\n\t\"net/http\"\n\tweb \"net/http\"\n\t_ \"net/http\"\n\t. \"net/http\"\n\t\"github.com/go-chi/chi/v5\"\n\t\"github.com/go-chi/chi/v5/middleware\"\n\t\"example.com/v1\"\n)\n",
    )]);
    let file = unit.files[0].syntax().expect("the test file parses");
    assert_eq!(file.names(|path| path == "net/http"), ["http", "web"]);
    assert_eq!(
        file.names(|path| is_library(path, "github.com/go-chi/chi")),
        ["chi"]
    );
    assert_eq!(default_name("example.com/v1"), "v1");
    assert_eq!(default_name("example.com/x/v12"), "x");
    assert!(!is_major_version("v01x"));
    assert!(is_library("github.com/go-chi/chi", "github.com/go-chi/chi"));
    assert!(!is_library(
        "github.com/go-chi/chi/middleware",
        "github.com/go-chi/chi"
    ));
}

#[test]
fn the_walk_enters_and_leaves_each_node_once() {
    let unit = unit_of(&[("a.go", "package a\n\nfunc f() { g(func() { h() }) }\n")]);
    let syntax = unit.files[0].syntax().expect("the test file parses");
    let root = syntax.tree.root_node();
    let mut depth = 0i64;
    let mut most = 0i64;
    let mut count = 0;
    walk(root, |step| match step {
        Step::Enter(_) => {
            depth += 1;
            count += 1;
            most = most.max(depth);
        }
        Step::Leave(_) => depth -= 1,
    });
    assert_eq!(depth, 0);
    assert_eq!(count, nodes(root).len());
    let mut skipped = 0;
    walk_skipping(root, &|node| node.kind() == "func_literal", |step| {
        if matches!(step, Step::Enter(_)) {
            skipped += 1;
        }
    });
    assert!(skipped < count);
}
