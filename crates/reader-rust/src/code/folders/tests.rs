use ikarita_model::FolderUse;

use super::Start::{Crate, File, Run};
use super::{ScopeFolders, Start};
use crate::code::{PathBudget, scope_code};

fn read(text: &str) -> ScopeFolders {
    let file = syn::parse_file(text).expect("the test text parses");
    scope_code(&file.items, true, &PathBudget::new()).folders
}

/// The folders as `(start, path, open)`, and each path where the code
/// serves one.
fn found(folders: &ScopeFolders) -> Vec<(Start, &str, bool)> {
    let list = folders.found.iter();
    list.map(|f| (f.start, f.path.as_str(), f.open)).collect()
}

const USES: &str = r"
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use tower_http::services::{ServeDir, ServeFile};
use actix_files::{Files, NamedFile};
use rocket::fs::{FileServer, relative};
use include_dir::{include_dir, Dir};
";

fn body(text: &str) -> ScopeFolders {
    read(&format!("{USES}\nasync fn f(slug: &str) {{ {text}; }}"))
}

#[test]
fn each_call_that_reads_gives_its_path() {
    for (call, start, path, open) in [
        (
            "fs::read_to_string(\"content/a.md\")",
            Run,
            "content/a.md",
            false,
        ),
        (
            "std::fs::read(\"content/a.bin\")",
            Run,
            "content/a.bin",
            false,
        ),
        ("fs::read_dir(\"content\")", Run, "content", false),
        (
            "tokio::fs::read_to_string(\"content/a.md\").await",
            Run,
            "content/a.md",
            false,
        ),
        (
            "tokio::fs::File::open(\"content/a.md\").await",
            Run,
            "content/a.md",
            false,
        ),
        ("File::open(\"content/a.md\")?", Run, "content/a.md", false),
        (
            "fs::read_to_string(format!(\"content/{slug}.md\"))",
            Run,
            "content",
            true,
        ),
        (
            "fs::read_to_string(Path::new(\"content\").join(slug))",
            Run,
            "content",
            true,
        ),
        (
            "fs::read(Path::new(\"content\").join(\"a.md\"))",
            Run,
            "content/a.md",
            false,
        ),
        (
            "let dir = PathBuf::from(\"content\"); fs::read_dir(&dir)",
            Run,
            "content",
            false,
        ),
        (
            "fs::read(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/content/a.md\"))",
            Crate,
            "content/a.md",
            false,
        ),
        (
            "fs::read_dir(Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"content\"))",
            Crate,
            "content",
            false,
        ),
        (
            "include_str!(\"../content/a.md\")",
            File,
            "../content/a.md",
            false,
        ),
        ("include_bytes!(\"a.bin\")", File, "a.bin", false),
        (
            "include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/content/a.md\"))",
            Crate,
            "content/a.md",
            false,
        ),
    ] {
        let folders = body(call);
        assert_eq!(found(&folders), [(start, path, open)], "{call}");
        assert_eq!(folders.found[0].used, FolderUse::Read, "{call}");
        assert_eq!(folders.read_dynamic, None, "{call}");
    }
}

#[test]
fn a_folder_in_the_program_is_held() {
    for (text, path) in [
        (
            "static SITE: Dir = include_dir!(\"$CARGO_MANIFEST_DIR/site\");",
            "site",
        ),
        ("static SITE: Dir = include_dir!(\"site\");", "site"),
        (
            "#[derive(RustEmbed)] #[folder = \"site/\"] struct Site;",
            "site/",
        ),
        (
            "#[derive(rust_embed::Embed)] #[folder = \"$CARGO_MANIFEST_DIR/../site\"] struct S;",
            "../site",
        ),
    ] {
        let folders = read(&format!("{USES}\n{text}"));
        assert_eq!(found(&folders), [(Crate, path, false)], "{text}");
        assert_eq!(folders.found[0].used, FolderUse::Hold, "{text}");
    }
    // Another derive with a `folder` attribute is no embedded folder.
    let folders = read("#[derive(Other)] #[folder = \"site\"] struct S;");
    assert_eq!(found(&folders), []);
}

#[test]
fn each_file_server_gives_its_folder_and_its_path() {
    for (call, start, at) in [
        (
            "Router::new().nest_service(\"/s\", ServeDir::new(\"site\"))",
            Run,
            Some("/s"),
        ),
        (
            "Router::new().fallback_service(ServeDir::new(\"site\"))",
            Run,
            Some("/"),
        ),
        (
            "let files = ServeDir::new(\"site\"); Router::new().nest_service(\"/s/\", files)",
            Run,
            Some("/s"),
        ),
        (
            "Router::new().nest(\"/v1\", Router::new().nest_service(\"/s\", ServeDir::new(\"site\")))",
            Run,
            Some("/v1/s"),
        ),
        ("make(ServeDir::new(\"site\"))", Run, None),
        (
            "Router::new().nest_service(BASE, ServeDir::new(\"site\"))",
            Run,
            None,
        ),
        (
            "App::new().service(Files::new(\"/s\", \"site\"))",
            Run,
            Some("/s"),
        ),
        (
            "App::new().service(web::scope(\"/v1\").service(Files::new(\"/s\", \"site\")))",
            Run,
            Some("/v1/s"),
        ),
        ("NamedFile::open(\"site\")", Run, None),
        (
            "rocket::build().mount(\"/\", FileServer::from(\"site\"))",
            Run,
            Some("/"),
        ),
        (
            "rocket::build().mount(\"/s\", FileServer::from(relative!(\"site\")))",
            Crate,
            Some("/s"),
        ),
        ("warp::fs::dir(\"site\")", Run, None),
        (
            "ServeDir::new(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/site\"))",
            Crate,
            None,
        ),
    ] {
        let folders = body(call);
        assert_eq!(found(&folders), [(start, "site", false)], "{call}");
        let used = FolderUse::Serve(at.map(str::to_owned));
        assert_eq!(folders.found[0].used, used, "{call}");
    }
}

#[test]
fn a_path_that_is_not_fixed_gives_its_first_line() {
    let folders = body("fs::read(slug);\nfs::read(slug)");
    assert_eq!(
        (folders.read_dynamic, folders.serve_dynamic),
        (Some(9), None)
    );
    let folders = body("ServeDir::new(slug)");
    assert_eq!(
        (folders.read_dynamic, folders.serve_dynamic),
        (None, Some(9))
    );
}

#[test]
fn what_is_no_read_of_the_app_gives_nothing() {
    for text in [
        // A test, the text of a doc comment, and what a build script writes.
        "#[cfg(test)] fn t() { std::fs::read(\"content/a.md\"); }",
        "#[test] fn t() { std::fs::read(\"content/a.md\"); }",
        "#[doc = include_str!(\"../README.md\")] fn f() {}",
        "fn f() { include_str!(concat!(env!(\"OUT_DIR\"), \"/a.rs\")); }",
        // The method of another type, and another function `read`.
        "fn f(store: Store) { store.read(\"content/a.md\"); }",
        "use other::read; fn f() { read(\"content/a.md\"); }",
    ] {
        let folders = read(text);
        assert_eq!(folders, ScopeFolders::default(), "{text}");
    }
}
