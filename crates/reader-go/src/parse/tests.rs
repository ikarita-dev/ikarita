use super::{GoParser, Import};
use crate::doc::FileDoc;

fn parse(text: &[u8]) -> Option<super::GoFile> {
    let mut parser = GoParser::new().expect("the grammar loads");
    parser.parse(text)
}

fn import(path: &str, line: u32) -> Import {
    Import {
        path: Some(path.to_owned()),
        name: None,
        line,
    }
}

fn named(path: &str, name: &str, line: u32) -> Import {
    Import {
        name: Some(name.to_owned()),
        ..import(path, line)
    }
}

#[test]
fn a_file_gives_its_package_its_imports_and_its_doc_comment() {
    let file = parse(
        b"// Package orders keeps orders.\npackage orders\n\nimport \"C\"\n\nimport (\n\t_ \"a/b\"\n\t. \"a/c\"\n\tq \"a/d\"\n\t`a/e`\n)\n\nimport \"a/b\"\n",
    )
    .expect("it parses");
    assert_eq!(file.package, "orders");
    assert_eq!(
        file.imports,
        [
            import("C", 4),
            named("a/b", "_", 7),
            named("a/c", ".", 8),
            named("a/d", "q", 9),
            import("a/e", 10),
            import("a/b", 13),
        ]
    );
    assert_eq!(
        file.doc,
        Some(FileDoc {
            text: "Package orders keeps orders.".to_owned(),
            first_line: 1,
            last_line: 1,
        })
    );
}

#[test]
fn a_comment_after_the_clause_is_not_a_doc_comment() {
    let file = parse(b"package a // Package a is not here.\n\n// Not here.\nfunc f() {}\n")
        .expect("it parses");
    assert_eq!(file.doc, None);
    let file = parse(b"// Text.\n\npackage a\n").expect("it parses");
    assert_eq!(file.doc, None);
}

#[test]
fn a_file_with_a_syntax_error_does_not_parse() {
    for text in [
        b"package a\n\nfunc broken( {\n".as_slice(),
        b"package a\n\nimport (\n\t\"x\"\n",
        b"package 42\n",
        b"// \xff\npackage a\n",
        b"",
    ] {
        assert_eq!(parse(text), None, "{}", String::from_utf8_lossy(text));
    }
}
