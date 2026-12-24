use ikarita_model::{
    FactKind, Facts, Folder, Output, PartFact, PartKind, Place, ReaderId, Role, ServedFact,
    StableName,
};

use super::served_uses;
use crate::run::ReaderFacts;

const APP: PartKind = PartKind::new("site", Role::App, "website");
const CRATE: PartKind = PartKind::new("crate", Role::App, "crate");

fn app(kind: &PartKind, name: &str, folder: &str, website: bool) -> PartFact {
    let mut part = PartFact::new(StableName::from_text(name), kind, name, Place::file("a"));
    part.folder = Some(Folder::new(folder).expect("a folder"));
    if website {
        part.outputs.push(Output::Website);
    }
    part
}

fn run(files: &[&str]) -> Vec<(String, String, FactKind)> {
    let rust = Facts {
        parts: vec![app(&CRATE, "crate:api", "two/crates/api", false)],
        served: vec![ServedFact {
            from_path: "two/crates/api/build/index.js".to_owned(),
            to_path: "two/dist".to_owned(),
            place: Place::line("two/wrangler.jsonc", 3),
            name: "dist".to_owned(),
            served_at: None,
        }],
        ..Facts::default()
    };
    let js = Facts {
        parts: vec![
            app(&APP, "site:two", "two", true),
            app(&APP, "site:two/admin", "two/admin", true),
        ],
        ..Facts::default()
    };
    let all = [
        ReaderFacts {
            reader: ReaderId::Rust,
            facts: rust,
        },
        ReaderFacts {
            reader: ReaderId::Js,
            facts: js,
        },
    ];
    let files: Vec<String> = files.iter().map(|f| (*f).to_owned()).collect();
    let (uses, entries, _) = served_uses(&all, &files);
    assert!(entries.is_empty());
    uses.into_iter()
        .map(|u| (u.from.to_string(), u.to.to_string(), u.fact))
        .collect()
}

#[test]
fn a_folder_out_of_the_tree_above_another_website_is_approximate() {
    assert_eq!(
        run(&["two/index.html", "two/admin/index.html"]),
        [(
            "crate:api".to_owned(),
            "site:two".to_owned(),
            FactKind::ServedFolderAbove
        )]
    );
}

#[test]
fn the_same_folder_in_the_tree_is_exact() {
    assert_eq!(
        run(&[
            "two/index.html",
            "two/admin/index.html",
            "two/dist/index.html"
        ]),
        [(
            "crate:api".to_owned(),
            "site:two".to_owned(),
            FactKind::ServedFolder
        )]
    );
}
