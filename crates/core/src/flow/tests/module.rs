//! A module whose code is in several folders (33e): a small invented Go app.

use ikarita_model::Part;

use super::*;

const PACKAGES: [&str; 6] = [
    ".",
    "assets/docs",
    "cmd/shop",
    "internal/api",
    "internal/clock",
    "internal/store",
];
const FILES: [&str; 13] = [
    "assets/docs/docs.go",
    "assets/a.png",
    "assets/b.png",
    "assets/c.png",
    "cmd/shop/main.go",
    "go.mod",
    "internal/api/api.go",
    "internal/clock/clock.go",
    "internal/store/store.go",
    "orders.go",
    "other.go",
    "ui/main.go",
    "web/templates/list.html",
];

fn made() -> CoreMap {
    let app = "go-module:.";
    let mut maker = MapMaker::new()
        .tops(&[app, "go-module:ui"])
        .with(app, |part| part.code = Place::file("go.mod"))
        .with("go-module:ui", |part| part.code = Place::file("ui/go.mod"));
    for folder in PACKAGES {
        let own = format!("go-package:{folder}");
        let set = |part: &mut Part| {
            let file = FILES
                .iter()
                .find(|file| file.rsplit_once('/').map_or(".", |own| own.0) == folder);
            part.code = Place::file(file.map_or("orders.go", |file| *file));
            part.word = "Go package".to_owned();
        };
        maker = maker.inside(app, &[&own]).with(&own, set);
    }
    let map = maker.build();
    let mut tree = TreeFacts::default();
    tree.folders.insert(name(app), ".".to_owned());
    tree.folders.insert(name("go-module:ui"), "ui".to_owned());
    let kind = |path: &&str| ((*path).to_owned(), Reason::Kind("a file"));
    tree.reasons = FILES.iter().map(kind).collect();
    let start = |label: &str, to: &str| RouteStart {
        owner: name("go-package:cmd/shop"),
        label: label.to_owned(),
        place: Place::file("cmd/shop/main.go"),
        way_in: "cmd/shop/main.go".to_owned(),
        through: Vec::new(),
        to: Some(Stop::member(to, "one")),
    };
    let step = |from: &str, to: Stop| StepFact {
        from: Stop::member(from, "one"),
        to,
        sure: true,
    };
    let store = "internal/store/store.go";
    let facts = Facts {
        can_reach: true,
        starts: vec![
            start("GET /a", "internal/api/api.go"),
            start("GET /b", "orders.go"),
        ],
        steps: vec![
            step("internal/api/api.go", Stop::member(store, "one")),
            step("orders.go", Stop::member("internal/clock/clock.go", "one")),
            step("orders.go", Stop::file("web/templates/list.html")),
        ],
        tables: vec![TableFact {
            from: Stop::member(store, "one"),
            table: "items".to_owned(),
            access: TableAccess::Read,
            sure: true,
            place: Place::file(store),
        }],
        ..Facts::default()
    };
    let all = [ReaderFacts {
        reader: ReaderId::Go,
        facts,
    }];
    let flows = flows(&map, &all, &tree);
    CoreMap {
        contents: Vec::new(),
        map,
        tree,
        reach: Default::default(),
        flows,
        from_files: Vec::new(),
        unread: Vec::new(),
        tables: Default::default(),
        tables_made: Vec::new(),
        work: Default::default(),
    }
}

#[test]
fn each_folder_of_code_is_a_box_and_a_folder_with_no_code_gives_its_folders() {
    let made = made();
    let [flow] = made.flows.as_slice() else {
        panic!("one flow");
    };
    assert_eq!(flow.name, "Go packages");
    let boxes: BTreeSet<(&str, Column)> = flow
        .boxes
        .iter()
        .map(|own| (own.name.as_str(), own.column))
        .collect();
    let expected = [
        ("assets/docs/", Column::Helper),
        ("cmd/shop/", Column::WayIn),
        ("internal/api/", Column::Answers),
        ("internal/clock/", Column::Helper),
        ("internal/store/", Column::Asked),
        ("orders.go", Column::Answers),
        ("other files", Column::Helper),
    ];
    assert_eq!(boxes, expected.into_iter().collect());
    // The code of the module in `ui/` is not in this module.
    assert_eq!(flow.files, 7);
    let store = own(flow, "internal/store/");
    assert_eq!(store.aside.as_deref(), Some("for api/"));
    // The box of the part of the root folder is the one of its other files.
    assert_eq!(own(flow, "other files").part, name("go-package:."));
    assert_eq!(own(flow, "other files").small, "1 file");
    assert_eq!(own(flow, "internal/clock/").small, "1");
}

#[test]
fn a_folder_at_the_top_has_a_quiet_box_when_most_of_it_is_in_no_box() {
    let made = made();
    let flow = &made.flows[0];
    let held: Vec<&str> = flow.held.iter().map(String::as_str).collect();
    // `assets/` has one package and three pictures, and `ui/` its own App.
    assert_eq!(held, ["cmd", "internal", "web"]);
    let pages = flow.pages.as_ref().expect("the pages");
    assert_eq!((pages.name.as_str(), pages.rows.len()), ("web/", 1));
}

/// The files of `other files` have no folder of their own, so the view
/// Change finds the box by the file.
#[test]
fn a_changed_file_beside_the_manifest_keeps_its_box_in_a_long_list() {
    let made = made();
    let mut flow = made.flows[0].clone();
    let helper = own(&flow, "internal/clock/").clone();
    flow.boxes.extend((0..12).map(|at| FlowBox {
        part: name(&format!("go-package:internal/extra{at:02}")),
        name: format!("internal/extra{at:02}/"),
        small: "2".to_owned(),
        ..helper.clone()
    }));
    let hides = |changes: &[PartChange]| {
        let changed = Changed::of(changes);
        let (hidden, _) =
            super::super::more::hidden(&flow, &flow.boxes, Some(&changed), &BTreeSet::new());
        hidden.contains(&name("go-package:."))
    };
    assert!(hides(&[]));
    let mut app = changed_part("go-module:.");
    app.files = vec!["other.go".to_owned()];
    assert!(!hides(&[app]));
}
