//! The folders of `//go:embed`.

use super::{facts, read, serve};

/// A file of the package `web` with one variable of `//go:embed`.
fn embedded(pattern: &str, rest: &str) -> String {
    format!(
        "package web\nimport (\n\"embed\"\n\"html/template\"\n\"io/fs\"\n\"net/http\"\n)\n//go:embed {pattern}\nvar files embed.FS\n{rest}\n"
    )
}

#[test]
fn an_embedded_folder_is_what_the_code_does_with_it() {
    let tree = ["web/dist/app.js", "web/pages/a.html", "web/posts/a.md"];
    let one = |pattern: &str, rest: &str| facts(&[("web/web.go", &embedded(pattern, rest))], &tree);
    // The program serves it, also below a folder of the variable.
    let found = one(
        "all:dist/*",
        "func f() { sub, _ := fs.Sub(files, \"dist\"); http.Handle(\"/\", http.FileServer(http.FS(sub))) }",
    );
    assert_eq!(found.served, serve("web/dist", Some("/")));
    let found = one(
        "dist",
        "func f() { http.Handle(\"/\", http.FileServerFS(files)) }",
    );
    assert_eq!(found.served, serve("web/dist", Some("/dist")));
    // A template engine reads it.
    let found = one(
        "pages/*.html",
        "var t = template.Must(template.ParseFS(files, \"pages/*\"))",
    );
    assert_eq!((found.served, found.reads), (vec![], vec![]));
    // The code does not say it: the files of the folder do.
    let found = one("posts", "");
    assert_eq!(found.reads, read("web/posts", false));
    let found = one("dist", "");
    assert_eq!(found.served, serve("web/dist", None));
}

#[test]
fn an_embedded_folder_goes_through_the_names_of_the_packages() {
    let web = embedded(
        "dist",
        "func Assets() fs.FS { sub, err := fs.Sub(files, \"dist\"); if err != nil { panic(err) }; return sub }",
    );
    let main = "package main\nimport (\n\"net/http\"\n\"a.dev/shop/web\"\n)\nvar server = http.FileServer(http.FS(web.Assets()))\nfunc main() { http.Handle(\"/app/\", http.StripPrefix(\"/app\", server)) }\n";
    let found = facts(
        &[("main.go", main), ("web/web.go", &web)],
        &["web/dist/app.js"],
    );
    assert_eq!(found.served, serve("web/dist", Some("/app")));
}

#[test]
fn a_pattern_below_another_pattern_gives_no_second_line() {
    let source = embedded("dist dist/js", "");
    let found = facts(&[("web/web.go", &source)], &["web/dist/js/app.js"]);
    assert_eq!(found.served, serve("web/dist", None));
}
