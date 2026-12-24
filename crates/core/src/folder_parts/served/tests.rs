//! The static folder of a program (28a, D715), from facts made in the test.

use ikarita_model::{Facts, Output, PartFact, PartKind, Place, ReaderId, Role, ServedFact};

use super::add_served;
use crate::folder_parts::is_static;
use crate::run::ReaderFacts;
use crate::tests::kinds::{CRATE, MODULE};
use crate::tests::{folder, name, part, strings};

fn app(stable_name: &str, path: &str) -> PartFact {
    let mut part = part(stable_name, &CRATE, path);
    part.folder = Some(folder(path));
    part.own_files = strings(&[&format!("{path}/main.rs")]);
    part
}

fn website(stable_name: &str, path: &str) -> PartFact {
    let mut part = app(stable_name, path);
    part.own_files = strings(&[&format!("{path}/app.ts")]);
    part.outputs = vec![Output::Website];
    part
}

fn served(from: &str, to: &str, at: Option<&str>) -> ServedFact {
    ServedFact {
        from_path: format!("{from}/main.rs"),
        to_path: to.to_owned(),
        place: Place::line(&format!("{from}/main.rs"), 4),
        name: to.to_owned(),
        served_at: at.map(str::to_owned),
    }
}

/// The parts after the join: of the reader of the programs and of another
/// reader.
fn join(
    parts: Vec<PartFact>,
    served: Vec<ServedFact>,
    other: Vec<PartFact>,
    files: &[&str],
) -> Vec<PartFact> {
    let mut all = [
        ReaderFacts {
            reader: ReaderId::Rust,
            facts: Facts {
                parts,
                served,
                ..Facts::default()
            },
        },
        ReaderFacts {
            reader: ReaderId::Js,
            facts: Facts {
                parts: other,
                ..Facts::default()
            },
        },
    ];
    add_served(&mut all, &strings(files));
    all.into_iter()
        .flat_map(|facts| facts.facts.parts)
        .collect()
}

/// Each static folder: its path, its parent and where it is served.
fn made(parts: &[PartFact]) -> Vec<(String, String, String)> {
    parts
        .iter()
        .filter(|part| is_static(part))
        .map(|part| {
            let at = part.facts.iter().map(|fact| fact.value.as_str());
            (
                part.folder.as_ref().unwrap().as_str().to_owned(),
                part.parent.as_ref().unwrap().to_string(),
                at.collect::<Vec<_>>().join("|"),
            )
        })
        .collect()
}

fn one(path: &str, parent: &str, at: &str) -> Vec<(String, String, String)> {
    vec![(path.to_owned(), parent.to_owned(), at.to_owned())]
}

#[test]
fn the_folder_is_in_the_app_that_serves_it() {
    let found = join(
        vec![app("crate:api", "api")],
        vec![
            served("api", "static", Some("/s")),
            served("api", "static", Some("/")),
        ],
        vec![],
        &["api/main.rs", "static/a.css"],
    );
    assert_eq!(made(&found), one("static", "crate:api", "/, /s"));
}

#[test]
fn of_two_apps_the_one_with_the_folder_above_contains_it() {
    let apps = || vec![app("crate:api", "api"), app("crate:web", "web")];
    let both = |to: &str| vec![served("api", to, None), served("web", to, Some("/"))];
    let files = [
        "api/main.rs",
        "static/a.css",
        "web/main.rs",
        "web/static/a.css",
    ];
    let found = join(apps(), both("web/static"), vec![], &files);
    assert_eq!(made(&found), one("web/static", "crate:web", "/"));
    // Beside both: the first by name.
    let found = join(apps(), both("static"), vec![], &files);
    assert_eq!(made(&found), one("static", "crate:api", ""));
}

#[test]
fn it_takes_the_place_of_the_folder_part_of_its_path() {
    const JS_FOLDER: PartKind = PartKind::new("js-folder", Role::Inside, "folder");
    let mut inside = part("js-folder:static", &JS_FOLDER, "static/a.js");
    inside.parent = Some(name("js-app:."));
    let mut file = part("js-file:static/a.js", &MODULE, "static/a.js");
    file.parent = Some(name("js-folder:static"));
    file.own_files = strings(&["static/a.js"]);
    let found = join(
        vec![app("crate:api", "api")],
        vec![served("api", "static", None)],
        vec![inside, file],
        &["api/main.rs", "static/a.css", "static/a.js"],
    );
    assert_eq!(made(&found), one("static", "js-app:.", ""));
    let file = found
        .iter()
        .find(|part| part.name == name("js-file:static/a.js"));
    assert_eq!(file.unwrap().parent, Some(name("static-folder:static")));
    assert!(
        found
            .iter()
            .all(|part| part.name != name("js-folder:static"))
    );
}

#[test]
fn a_website_keeps_its_folders() {
    let api = || vec![app("crate:api", "api")];
    for to in ["web", "web/dist", "web/files"] {
        let found = join(
            api(),
            vec![served("api", to, Some("/"))],
            vec![website("js-app:web", "web")],
            &[
                "api/main.rs",
                "web/app.ts",
                "web/dist/a.js",
                "web/files/a.css",
            ],
        );
        assert_eq!(made(&found), [], "{to}");
    }
}

#[test]
fn a_folder_that_is_not_there_or_holds_code_is_no_static_folder() {
    let mut module = part("module:api::web", &MODULE, "api/web/mod.rs");
    module.own_files = strings(&["api/web/mod.rs"]);
    module.parent = Some(name("crate:api"));
    for (to, files) in [
        ("api/public", ["api/main.rs", "api/other/a.css"]),
        ("api/public", ["api/main.rs", "api/public/.gitkeep"]),
        ("api/web", ["api/main.rs", "api/web/mod.rs"]),
        ("api", ["api/main.rs", "api/web/mod.rs"]),
    ] {
        let found = join(
            vec![app("crate:api", "api"), module.clone()],
            vec![served("api", to, None)],
            vec![],
            &files,
        );
        assert_eq!(made(&found), [], "{to}");
    }
}

#[test]
fn a_folder_in_a_static_folder_is_no_second_one() {
    let found = join(
        vec![app("crate:api", "api")],
        vec![
            served("api", "static/css", None),
            served("api", "static", None),
        ],
        vec![],
        &["api/main.rs", "static/css/a.css"],
    );
    assert_eq!(made(&found), one("static", "crate:api", ""));
}
