//! An App with one source file: it has no part inside, and the page still
//! has a picture to open (33c).

use super::*;
use crate::flow::boxes::Child;
use crate::tests::kinds::{GO_PACKAGE, MODULE, map_part};

const FILE: &str = "src/main.rs";

fn small() -> CoreMap {
    let app = name("crate:shop");
    let maker = MapMaker::new().tops(&["crate:shop"]);
    let map = maker
        .with("crate:shop", |part| part.code = Place::file(FILE))
        .build();
    let facts = Facts {
        can_reach: true,
        starts: vec![RouteStart {
            owner: app.clone(),
            label: "GET /orders".to_owned(),
            place: Place::file(FILE),
            way_in: FILE.to_owned(),
            through: Vec::new(),
            to: Some(Stop::member(FILE, "orders")),
        }],
        ..Facts::default()
    };
    let mut core = core(&FOLDERS);
    core.tree.reasons = [(FILE.to_owned(), Reason::Kind("a file"))].into();
    let reader = ReaderId::Rust;
    core.flows = flows(&map, &[ReaderFacts { reader, facts }], &core.tree);
    core.map = map;
    core
}

#[test]
fn the_file_is_the_box_of_the_app() {
    let core = small();
    let app = name("crate:shop");
    let own = own(&core.flows[0], "main.rs");
    assert_eq!((&own.part, own.column), (&app, Column::WayIn));
}

#[test]
fn the_page_has_the_picture_that_it_opens() {
    let core = small();
    let home = page_home(&core);
    assert_eq!(home, Some(name("crate:shop")));
    for levels in [
        made_levels(&core, None),
        view_levels(&core, Some(&core), &[]),
    ] {
        let level = levels.iter().find(|level| level.open == home);
        assert!(level.is_some_and(|level| level.flow.is_some()));
    }
    let change = page_change(&core, &core);
    assert_eq!(change.levels.len(), 2);
}

/// The words of a request need its lines, and a flow has other lines: the
/// two in one App stopped the tool (33h, D951).
#[test]
fn an_app_with_the_picture_of_a_request_keeps_it() {
    let core = core(&FOLDERS);
    let mut levels = made_levels(&core, None);
    let app = Some(name("crate:shop"));
    let own = levels.iter_mut().find(|level| level.open == app);
    let own = own.expect("the level of the App");
    own.flow = None;
    own.request = Some(crate::request::Request::default());
    let levels = crate::flow::with_flows(levels, &core, None, None);
    let own = levels.iter().find(|level| level.open == app);
    let own = own.expect("the level of the App");
    assert!(own.request.is_some() && own.flow.is_none());
}

/// The place of a Python folder is its first file: the box of this file is
/// the file, and not the folder around it.
#[test]
fn the_box_of_a_file_is_the_file_and_not_a_folder_with_its_place() {
    let [file, folder] = ["module:src/db.py", "go-package:src"];
    let place = Place::file("src/db.py");
    let of = |own: &str, kind| map_part(own, kind, own, None, place.clone());
    let parts = [of(file, &MODULE), of(folder, &GO_PACKAGE)];
    for [one, two] in [[0, 1], [1, 0]] {
        let mut child = Child::default();
        child.see(&parts[one], "src", "db.py");
        child.see(&parts[two], "src", "db.py");
        assert_eq!(child.part.map(|part| &part.name), Some(&name(file)));
    }
}
