//! A served folder whose path one file alone does not say (33e, D869).

use super::*;

const NAMES: &str = "package main\nconst staticDir = \"static\"\n";

fn served_by(call: &str, tree: &[&str]) -> Facts {
    let source = format!(
        "package main\nimport \"net/http\"\nimport \"path/filepath\"\nfunc main() {{\n\tfs := http.FileServer(http.Dir({call}))\n\thttp.Handle(\"/\", fs)\n}}\n"
    );
    facts(&[("main.go", &source), ("names.go", NAMES)], tree)
}

#[test]
fn a_constant_of_another_file_and_a_setting_before_the_folder_give_the_folder() {
    for call in [
        "staticDir",
        "filepath.Join(app.cfg.StaticParent, staticDir)",
        "app.cfg.StaticParent + \"/static\"",
    ] {
        let found = served_by(call, &["static/app.css"]);
        assert_eq!(found.served, serve("static", Some("/")), "{call}");
        assert_eq!(found.entries, [], "{call}");
    }
}

#[test]
fn a_setting_before_a_folder_that_is_not_here_gives_the_entry() {
    for call in [
        "filepath.Join(app.cfg.Data, \"uploads\")",
        "app.cfg.Data",
        "app.cfg.Data + \"static\"",
    ] {
        let found = served_by(call, &["static/app.css"]);
        assert_eq!(found.served, [], "{call}");
        let entry = (SERVED_NOT_FIXED.to_owned(), "main.go:5".to_owned());
        assert_eq!(found.entries, [entry], "{call}");
    }
}
