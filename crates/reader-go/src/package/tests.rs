use ikarita_model::{Folder, Kind, PartFact, Place, StableName, Text};

use super::{ReadPackage, module_part, package_doc};
use crate::doc::FileDoc;
use crate::modules::Module;
use crate::parse::GoFile;

fn file(doc: Option<(&str, u32, u32)>) -> GoFile {
    GoFile {
        package: "a".to_owned(),
        imports: Vec::new(),
        doc: doc.map(|(text, first_line, last_line)| FileDoc {
            text: text.to_owned(),
            first_line,
            last_line,
        }),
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
    }
}

fn package(module: &Module, short: &str, doc: Option<Text>) -> ReadPackage {
    let mut part = PartFact::new(
        StableName::from_text(&format!("go-package:{short}")),
        Kind::GoPackage,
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
