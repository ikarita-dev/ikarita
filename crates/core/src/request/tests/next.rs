//! The picture of an App whose folders are its routes (33g): the frame with
//! the URL of each row, the code before it, and the way back from the
//! browser.

use ikarita_model::{Fact, FactKind, FactName, Map, Page, Part, PartKind, Place, Role, Station};

use super::super::Look;
use super::maps::{at, made, part, uses};
use crate::levels::page_levels;
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::tests::name;

const APP: PartKind = PartKind::new("js-app", Role::App, "Next.js app");
const FOLDER: PartKind = PartKind::new("js-folder", Role::Inside, "folder");
const FILE: PartKind = PartKind::new("js-file", Role::Inside, "TypeScript file");
const DATABASE: PartKind = PartKind::new("database", Role::Data, "PostgreSQL database");

pub(super) fn file(path: &str) -> Part {
    let (folder, label) = path.rsplit_once('/').unwrap_or(("", path));
    let parent = match folder {
        "" => "js-app:.".to_owned(),
        _ => format!("js-folder:{folder}"),
    };
    let mut own = part(&FILE, path, label, Some(&parent));
    own.code = Place::file(path);
    own
}

fn page(path: &str, url: &str) -> Part {
    let mut own = file(path);
    own.pages = vec![Page {
        label: url.to_owned(),
        pattern: "page file".to_owned(),
        place: Place::file(path),
    }];
    own
}

/// An App with `count` pages, each one in its folder.
pub(super) fn next(count: usize) -> Map {
    let root = "js-app:.";
    let mut routes = part(&FOLDER, "app", "app", Some(root));
    routes.stations = vec![Station::WayIn, Station::Answer, Station::Page];
    routes.stations.sort_unstable();
    let mut form = file("components/form.tsx");
    form.facts = vec![Fact {
        name: FactName::RunsIn,
        value: "browser".to_owned(),
    }];
    let mut database = part(&DATABASE, "postgresql", "PostgreSQL", None);
    database.code = Place::line("package.json", 3);
    let mut parts = vec![
        part(&APP, ".", "desk", None),
        at(file("proxy.ts"), Station::WayIn),
        routes,
        page("app/page.tsx", "/"),
        part(&FOLDER, "app/rooms", "rooms", Some("js-folder:app")),
        page("app/rooms/page.tsx", "/rooms"),
        file("app/rooms/actions.ts"),
        at(
            part(&FOLDER, "components", "components", Some(root)),
            Station::Page,
        ),
        form,
        at(part(&FOLDER, "db", "db", Some(root)), Station::Data),
        file("db/rooms.ts"),
        database,
    ];
    let mut relations = vec![
        uses(
            "js-file:proxy.ts",
            "js-folder:app/rooms",
            FactKind::RunsRoute,
            Some("/rooms/:path*"),
        ),
        uses(
            "js-file:app/rooms/page.tsx",
            "js-file:components/form.tsx",
            FactKind::ShowsPage,
            Some("components/form.tsx"),
        ),
        uses(
            "js-file:components/form.tsx",
            "js-file:app/rooms/actions.ts",
            FactKind::CallsAction,
            Some("addRoom"),
        ),
        uses(
            "js-file:app/rooms/page.tsx",
            "js-file:db/rooms.ts",
            FactKind::Import,
            None,
        ),
        uses(
            "js-file:db/rooms.ts",
            "database:postgresql",
            FactKind::Package,
            Some("drizzle-orm"),
        ),
    ];
    for number in 0..count {
        let folder = format!("app/part{number:03}");
        parts.push(part(&FOLDER, &folder, &folder[4..], Some("js-folder:app")));
        let own = format!("{folder}/page.tsx");
        parts.push(page(&own, &folder[3..]));
        relations.push(uses(
            &format!("js-file:{own}"),
            "js-file:db/rooms.ts",
            FactKind::Import,
            None,
        ));
    }
    made(parts, relations)
}

fn placed(map: &Map) -> LevelPlaces {
    let mut levels = page_levels(map, None).into_iter();
    let level = levels.find(|level| level.open == Some(name("js-app:.")));
    places(
        &level
            .expect("the level of the App")
            .page_picture(map, "desk"),
    )
}

#[test]
fn the_picture_keeps_each_rule_for_1_12_and_200_folders() {
    for count in [1, 12, 200] {
        let map = next(count);
        map.check().expect("map data");
        assert_eq!(
            problems(&placed(&map)),
            Vec::<String>::new(),
            "{count} folders"
        );
    }
}

#[test]
fn each_folder_says_its_url_and_the_files_beside_its_page() {
    let drawn = placed(&next(1));
    let text = |part: &str| {
        let own = drawn.boxes.iter().find(|item| item.part == name(part));
        let own = own.unwrap_or_else(|| panic!("no box {part}"));
        (own.look, own.text.as_deref())
    };
    assert_eq!(text("js-folder:app").0, Some(Look::Frame));
    assert_eq!(
        text("js-folder:app/rooms"),
        (Some(Look::Small), Some("/rooms · + actions.ts"))
    );
    assert_eq!(text("js-folder:app/part000").1, Some("/part000"));
    assert_eq!(text("js-file:app/page.tsx").1, Some("/"));
    assert_eq!(text("js-file:proxy.ts").1, Some("runs before the routes"));
    assert_eq!(
        text("js-folder:components").1,
        Some("1 file, 1 run in the browser")
    );
}

#[test]
fn the_lines_follow_the_request_and_come_back_from_the_browser() {
    let drawn = placed(&next(12));
    let word = |from: &str, to: &str| {
        let mut lines = drawn.lines.iter();
        let line = lines.find(|line| line.from == name(from) && line.to == name(to));
        let line = line.unwrap_or_else(|| panic!("no line {from} -> {to}"));
        assert!(!line.quiet, "{from} -> {to}");
        line.word.as_ref().map(|word| word.text.clone())
    };
    for (from, to, expected) in [
        ("js-file:proxy.ts", "js-folder:app", "runs"),
        ("js-folder:app", "js-folder:db", "asks"),
        ("js-folder:app", "js-folder:components", "shows"),
        ("js-folder:components", "js-folder:app", "requests"),
        ("js-folder:db", "database:postgresql", "reads and writes"),
    ] {
        assert_eq!(word(from, to).as_deref(), Some(expected), "{from} -> {to}");
    }
}

/// In a blog, `lib/` reads the text of the pages: no other box says it.
#[test]
fn a_folder_that_reads_a_content_folder_has_a_box() {
    const CONTENT: PartKind = PartKind::new("content-folder", Role::Data, "content folder");
    let mut map = next(1);
    map.parts.extend([
        part(&FOLDER, "lib", "lib", Some("js-app:.")),
        file("lib/posts.ts"),
        part(&CONTENT, "content", "content", None),
    ]);
    map.relations.extend([
        uses(
            "js-file:app/page.tsx",
            "js-file:lib/posts.ts",
            FactKind::Import,
            None,
        ),
        uses(
            "js-file:lib/posts.ts",
            "content-folder:content",
            FactKind::ReadsFolder,
            Some("content"),
        ),
    ]);
    let map = made(map.parts, map.relations);
    let drawn = placed(&map);
    assert_eq!(problems(&drawn), Vec::<String>::new());
    let lib = name("js-folder:lib");
    let own = drawn.boxes.iter().find(|item| item.part == lib);
    assert_eq!(own.and_then(|item| item.look), Some(Look::Large));
    let mut lines = drawn.lines.iter().filter(|line| line.from == lib);
    let line = lines.next().expect("the line to the content");
    assert_eq!(
        (
            line.quiet,
            line.word.as_ref().map(|word| word.text.as_str())
        ),
        (false, Some("reads content"))
    );
}
