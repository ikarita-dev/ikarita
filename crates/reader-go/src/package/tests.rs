use ikarita_model::{Folder, PartFact, Place, StableName, Text};

use std::path::PathBuf;

use super::{Files, LIMIT, ReadPackage, module_part, package_doc, within_tokens};
use crate::doc::FileDoc;
use crate::modules::Module;
use crate::parse::GoFile;
use crate::parse::GoParser;
use crate::patterns::{GoSource, KEEP};

fn file(doc: Option<(&str, u32, u32)>) -> GoFile {
    GoFile {
        package: "a".to_owned(),
        imports: Vec::new(),
        doc: doc.map(|(text, first_line, last_line)| FileDoc {
            text: text.to_owned(),
            first_line,
            last_line,
        }),
        variables: Vec::new(),
        addresses: Vec::new(),
        host_dynamic: None,
        folders: crate::folders::GoFolders::default(),
        outline: crate::request::Outline::default(),
    }
}

#[test]
fn the_doc_comments_of_two_files_are_joined_with_the_place_of_the_first() {
    let content = vec![
        ("a/a.go".to_owned(), file(None)),
        ("a/b.go".to_owned(), file(Some(("Package a is one.", 2, 4)))),
        ("a/c.go".to_owned(), file(Some(("More text.", 1, 1)))),
    ];
    assert_eq!(
        package_doc(&content),
        Some(Text {
            text: "Package a is one.\n\nMore text.".to_owned(),
            place: Place::line("a/b.go", 2),
            last_line: 4,
        })
    );
    assert_eq!(package_doc(&content[..1]), None);
}

fn module(folder: &str, path: &str) -> Module {
    let folder = Folder::new(folder).expect("folder");
    Module {
        go_mod: if folder.as_str() == "." {
            "go.mod".to_owned()
        } else {
            format!("{folder}/go.mod")
        },
        name: StableName::of_go_module(&folder),
        folder,
        path: path.to_owned(),
        packages: Vec::new(),
        from_files: None,
    }
}

fn package(module: &Module, short: &str, doc: Option<Text>) -> ReadPackage {
    let mut part = PartFact::new(
        StableName::from_text(&format!("go-package:{short}")),
        &crate::kinds::GO_PACKAGE,
        short,
        Place::file("x.go"),
    );
    part.parent = Some(module.name.clone());
    part.doc_comment = doc;
    ReadPackage {
        part,
        import_path: String::new(),
        content: Vec::new(),
        broken: Vec::new(),
        refused: Vec::new(),
        second: Vec::new(),
        pattern_entries: Vec::new(),
    }
}

#[test]
fn a_module_in_the_root_folder_has_the_module_path_as_label_and_the_doc_of_its_root_package() {
    let root = module(".", "example.com/shop");
    let doc = Text {
        text: "Package shop sells.".to_owned(),
        place: Place::line("shop.go", 1),
        last_line: 1,
    };
    let packages = [
        package(&root, "cmd/shop", None),
        package(&root, ".", Some(doc.clone())),
    ];
    let part = module_part(&root, &packages);
    assert_eq!(part.name.as_str(), "go-module:.");
    assert_eq!(part.label, "example.com/shop");
    assert_eq!(part.code, Place::file("go.mod"));
    assert_eq!(part.doc_comment, Some(doc));
    assert_eq!(part.own_files, ["go.mod"]);
    assert!(part.outputs.is_empty() && part.tags.is_empty());
}

#[test]
fn a_module_with_no_root_package_has_no_doc_comment() {
    let tools = module("tools/sync", "example.com/sync");
    let packages = [package(&tools, "cmd/sync", None)];
    let part = module_part(&tools, &packages);
    assert_eq!(part.label, "tools/sync");
    assert_eq!(part.doc_comment, None);
    assert_eq!(
        part.folder,
        Some(Folder::new("tools/sync").expect("folder"))
    );
}

/// A Go file of `minus` operators: about `minus` tokens.
fn minus_file(minus: usize, route: &str) -> String {
    format!(
        "package a\n\nimport \"net/http\"\n\nvar _ = {}1\n\nfunc init() {{ http.HandleFunc(\"{route}\", nil) }}\n",
        "-".repeat(minus)
    )
}

#[test]
fn the_kept_syntax_trees_of_a_package_stay_within_the_budget() {
    // Three files of more than half the budget each: the reader keeps the
    // tree of the first one only, so that the memory of the patterns
    // depends on the largest file and not on the sum of the files (05a).
    let mut parser = GoParser::new().expect("the grammar loads");
    let mut files = Files::default();
    for name in ["a", "b", "c"] {
        let text = minus_file(KEEP / 2 + 100, &format!("/{name}"));
        let count = crate::tokens::count(text.as_bytes());
        assert!(count > KEEP / 2);
        let read = Some((text.into_bytes(), count));
        let path = format!("a/{name}.go");
        files.add(&mut parser, "a", &path, read, PathBuf::from("/nonexistent"));
    }
    assert_eq!(files.content.len(), 3);
    let kept: Vec<bool> = files.sources.iter().map(GoSource::is_kept).collect();
    assert_eq!(kept, [true, false, false]);
    assert!(files.kept <= KEEP);
    // Small files are all kept.
    let mut files = Files::default();
    for name in ["a", "b", "c"] {
        let text = minus_file(10, "/");
        let count = crate::tokens::count(text.as_bytes());
        let path = format!("a/{name}.go");
        files.add(
            &mut parser,
            "a",
            &path,
            Some((text.into_bytes(), count)),
            PathBuf::new(),
        );
    }
    assert!(files.sources.iter().all(GoSource::is_kept));
}

#[test]
fn a_file_whose_tree_is_not_kept_is_parsed_again_for_the_patterns() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/examples/go-pattern-net-http-route/repo");
    let main = "api/api.go";
    let source = GoSource::on_disk(main.to_owned(), Vec::new(), root.join(main));
    let syntax = source.syntax().expect("the file parses again");
    assert_eq!(syntax.names(|path| path == "net/http"), ["http"]);
    let missing = GoSource::on_disk(main.to_owned(), Vec::new(), root.join("missing.go"));
    assert!(missing.syntax().is_none());
}

#[test]
fn a_file_that_a_limit_refuses_is_not_a_broken_file() {
    let mut parser = GoParser::new().expect("the grammar loads");
    let mut files = Files::default();
    files.add(&mut parser, "a", "a/big.go", None, PathBuf::new());
    let text = b"package a\n\nfunc f( {\n".to_vec();
    let read = Some((text, 10));
    files.add(&mut parser, "a", "a/broken.go", read, PathBuf::new());
    assert_eq!(files.refused, ["a/big.go"]);
    assert_eq!(files.broken, ["a/broken.go"]);
}

/// A Go file of short tokens with `count` tokens: 10 tokens around
/// `1,` pairs, and a `;` when `count` is odd.
fn go_tokens(count: usize) -> String {
    let pairs = "1,".repeat((count - 10) / 2);
    let end = if count % 2 == 1 { ";" } else { "" };
    format!("package g\n\nvar x = []int{{{pairs}}}\n{end}")
}

#[test]
fn a_file_of_the_most_tokens_is_read_and_one_more_token_is_refused() {
    // The edge of the limit with no parse, so no time limit of a parse
    // child is involved: the test of the commands parses a file well
    // under the limit and refuses one well over it (05a).
    for (count, read) in [
        (crate::tokens::TOKENS, true),
        (crate::tokens::TOKENS + 1, false),
    ] {
        let text = go_tokens(count);
        assert_eq!(crate::tokens::count(text.as_bytes()), count);
        assert!((text.len() as u64) < LIMIT);
        let got = within_tokens(text.into_bytes()).map(|(_, tokens)| tokens);
        assert_eq!(got, read.then_some(count), "{count}");
    }
}
