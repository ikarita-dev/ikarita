//! The open folder of the helpers (33g): when it opens, its rows with their
//! words, the lines between them, and the places of the services.

use ikarita_model::{FactKind, Map, Part, PartKind, Role};

use super::super::work::{LINES, ROWS};
use super::super::{Item, Look, Work, with_data};
use super::maps::{part, uses};
use super::next::{file, next};
use crate::levels::{Level, folders, levels_with};
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::tests::name;

const FOLDER: PartKind = PartKind::new("js-folder", Role::Inside, "folder");
const MAIL: PartKind = PartKind::new("service", Role::Outside, "email service");
const OTHER: PartKind = PartKind::new("service", Role::Outside, "code hosting service");
const LIB: &str = "js-folder:lib";

/// An App with these files in `lib/`, and these uses from one of them to
/// another one, to a service or to the database.
fn app(files: &[&str], calls: &[(&str, &str)]) -> Map {
    let mut map = next(2);
    map.parts
        .push(part(&FOLDER, "lib", "lib", Some("js-app:.")));
    map.parts
        .extend(files.iter().map(|own| file(&format!("lib/{own}"))));
    let mut services: Vec<&str> = calls
        .iter()
        .filter_map(|(_, to)| to.strip_prefix("service:"))
        .collect();
    services.sort_unstable();
    services.dedup();
    map.parts.extend(services.into_iter().map(|own| {
        let kind = if own == "post" { &MAIL } else { &OTHER };
        let mut service: Part = part(kind, own, own, None);
        own.clone_into(&mut service.label);
        service
    }));
    for (from, to) in calls {
        let to = match to.contains(':') {
            true => (*to).to_owned(),
            false => format!("js-file:lib/{to}"),
        };
        let from = format!("js-file:lib/{from}");
        map.relations.push(uses(&from, &to, FactKind::Import, None));
    }
    map.relations.push(uses(
        "js-file:app/rooms/page.tsx",
        &format!("js-file:lib/{}", files[0]),
        FactKind::Import,
        None,
    ));
    map.sort();
    map.check().expect("map data");
    map
}

fn signs_in(file: &str) -> Work {
    Work {
        sign_ins: [format!("lib/{file}")].into(),
        ..Work::default()
    }
}

fn level(map: &Map, work: &Work) -> Level {
    let folders = folders(map);
    let levels = levels_with(map, None, Some(&folders), None, &[], work);
    let mut levels = with_data(levels, map, &Default::default()).into_iter();
    let found = levels.find(|level| level.open == Some(name("js-app:.")));
    found.expect("the level of the App")
}

fn lib(level: &Level) -> &Item {
    let mut items = level.request.as_ref().expect("a request").items.iter();
    items.find(|item| item.part == name(LIB)).expect("lib/")
}

fn rows(level: &Level) -> Vec<String> {
    let rows = lib(level).items.iter();
    rows.map(|row| format!("{}: {}", row.name, row.text.as_deref().unwrap_or("")))
        .collect()
}

fn placed(map: &Map, work: &Work) -> LevelPlaces {
    places(&level(map, work).page_picture(map, "desk"))
}

const WAY: [(&str, &str); 3] = [
    ("auth.ts", "email.ts"),
    ("email.ts", "transport.ts"),
    ("transport.ts", "service:post"),
];

#[test]
fn the_way_from_the_sign_in_to_the_service_is_first() {
    let files = ["transport.ts", "email.ts", "auth.ts", "code.ts", "text.ts"];
    let mut calls = WAY.to_vec();
    calls.push(("code.ts", "service:forge"));
    let map = app(&files, &calls);
    let mut work = signs_in("auth.ts");
    let way = |text: &str| {
        [
            "auth.ts: signs in".to_owned(),
            format!("email.ts: {text}"),
            "transport.ts: sends e-mails".to_owned(),
            "code.ts: asks forge".to_owned(),
        ]
    };
    let level = level(&map, &work);
    assert_eq!(rows(&level), way("1 file uses it"));
    let frame = lib(&level);
    assert_eq!((frame.look, frame.more.count), (Look::Frame, 1));
    let opened = frame.opened.as_ref().expect("the open folder");
    let lines: Vec<_> = opened
        .lines
        .iter()
        .map(|line| (line.from.key(), line.to.key(), line.word.as_deref()))
        .collect();
    assert_eq!(
        lines,
        [
            ("lib/auth.ts", "lib/email.ts", Some("sends e-mails")),
            ("lib/email.ts", "lib/transport.ts", None),
        ]
    );
    // The number of the functions, when the reader is certain of it.
    for (count, text) in [(1, "1 e-mail function"), (19, "19 e-mail functions")] {
        let pair = ("lib/email.ts".to_owned(), "lib/transport.ts".to_owned());
        work.functions.insert(pair, count);
        assert_eq!(rows(&self::level(&map, &work)), way(text));
    }
}

#[test]
fn the_folder_stays_closed_with_no_way_and_fewer_than_two_files_that_ask_a_service() {
    let one = app(&["auth.ts", "post.ts"], &[("post.ts", "service:post")]);
    for work in [Work::default(), signs_in("auth.ts")] {
        let level = level(&one, &work);
        let own = lib(&level);
        assert_eq!(
            (own.look, own.text.as_deref()),
            (Look::Large, Some("2 files"))
        );
    }
    let two = app(
        &["code.ts", "post.ts"],
        &[("post.ts", "service:post"), ("code.ts", "service:forge")],
    );
    let level = level(&two, &Work::default());
    assert_eq!(
        rows(&level),
        ["code.ts: asks forge", "post.ts: sends e-mails"]
    );
}

#[test]
fn a_file_that_asks_the_database_has_the_room_that_is_left() {
    let files = ["auth.ts", "post.ts", "orders.ts", "client.ts", "text.ts"];
    let map = app(
        &files,
        &[
            ("auth.ts", "post.ts"),
            ("post.ts", "service:post"),
            ("orders.ts", "database:postgresql"),
            ("client.ts", "database:postgresql"),
        ],
    );
    let mut work = signs_in("auth.ts");
    let tables = ["orders", "items", "users"].map(str::to_owned).to_vec();
    work.tables.insert("lib/orders.ts".to_owned(), tables);
    assert_eq!(
        rows(&level(&map, &work)),
        [
            "auth.ts: signs in",
            "post.ts: sends e-mails",
            "orders.ts: asks orders +2",
            "client.ts: asks the database",
        ]
    );
}

/// A sign-in that uses `count` files, each one with its own service, and each
/// file uses the next one. At most 8 services.
fn many(count: usize) -> Map {
    let names: Vec<String> = (0..count).map(|at| format!("f{at:02}.ts")).collect();
    let services: Vec<String> = (0..count).map(|at| format!("service:s{at:02}")).collect();
    let mut files = vec!["auth.ts"];
    files.extend(names.iter().map(String::as_str));
    let mut calls = Vec::new();
    for at in 0..count {
        calls.push(("auth.ts", names[at].as_str()));
        calls.push((names[at].as_str(), services[at % 8].as_str()));
        if at + 1 < count {
            calls.push((names[at].as_str(), names[at + 1].as_str()));
        }
    }
    app(&files, &calls)
}

#[test]
fn at_most_8_rows_and_6_lines_between_them() {
    let work = signs_in("auth.ts");
    for count in [1, 2, 7, 8, 16, 40] {
        let map = many(count);
        let level = level(&map, &work);
        let frame = lib(&level);
        assert_eq!(frame.items.len(), (count + 1).min(ROWS), "{count} files");
        assert_eq!(frame.items[0].name, "auth.ts");
        assert_eq!(frame.more.count, (count + 1).saturating_sub(ROWS));
        let request = level.request.as_ref().expect("a request");
        let is_row =
            |own: &ikarita_model::StableName| frame.items.iter().any(|item| item.part == *own);
        let shown = level.lines.iter().zip(&request.lines);
        let shown =
            shown.filter(|(line, look)| !look.quiet && is_row(&line.from) && is_row(&line.to));
        assert_eq!(shown.count(), (2 * count - 1).min(LINES), "{count} files");
        assert_eq!(problems(&placed(&map, &work)), Vec::<String>::new());
    }
}

#[test]
fn the_services_of_the_rows_are_below_the_folder_with_the_first_one_at_the_right() {
    let mut calls = WAY.to_vec();
    calls.push(("code.ts", "service:forge"));
    let files = ["auth.ts", "email.ts", "transport.ts", "code.ts"];
    let map = app(&files, &calls);
    let placed = placed(&map, &signs_in("auth.ts"));
    assert_eq!(problems(&placed), Vec::<String>::new());
    let x = |part: &str| {
        let mut boxes = placed.boxes.iter();
        let own = boxes.find(|own| own.part == name(part));
        own.expect("a box").x.value()
    };
    assert!(x("service:post") > x("service:forge"));
    assert!(x("service:forge") >= x(LIB));
    assert!(x("database:postgresql") < x(LIB));
}

#[test]
fn the_folder_stays_closed_when_the_open_one_makes_the_picture_too_small() {
    let mut map = many(3);
    let work = signs_in("auth.ts");
    assert_eq!(lib(&level(&map, &work)).look, Look::Frame);
    for at in 0..40 {
        let own = format!("other{at:02}");
        map.parts.push(part(&OTHER, &own, &own, None));
        let service = format!("service:{own}");
        let page = "js-file:app/rooms/page.tsx";
        map.relations
            .push(uses(page, &service, FactKind::Import, None));
    }
    map.sort();
    let level = level(&map, &work);
    let own = lib(&level);
    assert_eq!(
        (own.look, own.text.as_deref()),
        (Look::Large, Some("4 files"))
    );
}
