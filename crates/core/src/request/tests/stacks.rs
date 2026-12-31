//! The picture of an open folder (33i) in a Rails app: the URLs and not the
//! templates, the tables of the models, and one line from the routes.

use ikarita_model::{
    CONFIG_FOLDER, EntryPoint, Fact, FactKind, FactName, Interface, Map, ModelTable, Page, Part,
    PartKind, Place, ROUTE_FILE, Role, TEMPLATE_FOLDER,
};

use super::changed::core;
use super::maps::{files, made, part, uses};
use crate::build::CoreMap;
use crate::change::made_levels;
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::request::work::Access;
use crate::tests::name;

const APP: PartKind = PartKind::new("ruby-app", Role::App, "Rails app");
const FOLDER: PartKind = PartKind::new("ruby-folder", Role::Inside, "folder");
const FILE: PartKind = PartKind::new("ruby-file", Role::Inside, "Ruby file");
const DATABASE: PartKind = PartKind::new("database", Role::Data, "PostgreSQL database");

const CONTROLLERS: &str = "ruby-folder:app/controllers";
const VIEWS: &str = "template-folder:app/views";

fn file(path: &str, folder: &str) -> Part {
    let label = path.rsplit('/').next().unwrap_or(path);
    let mut part = part(&FILE, path, label, Some(folder));
    part.code = Place::file(path);
    part
}

/// A Rails app with six controllers, two models, and the templates of one
/// controller.
fn desk() -> Map {
    let root = Some("ruby-app:.");
    let mut routes = part(
        &ROUTE_FILE,
        "config/routes.rb",
        "routes.rb",
        Some("config-folder:config"),
    );
    routes.facts.push(Fact {
        name: FactName::Urls,
        value: "7".to_owned(),
    });
    let mut parts = vec![
        part(&APP, ".", "desk", None),
        part(&CONFIG_FOLDER, "config", "config", root),
        routes,
        part(&FOLDER, "app/controllers", "controllers", root),
        part(&FOLDER, "app/models", "models", root),
        file("app/models/room.rb", "ruby-folder:app/models"),
        file("app/models/guest.rb", "ruby-folder:app/models"),
        part(&TEMPLATE_FOLDER, "app/views", "views", root),
        files(
            part(&TEMPLATE_FOLDER, "app/views/c0", "c0", Some(VIEWS)),
            &["app/views/c0/a.erb", "app/views/c0/b.erb"],
        ),
        part(&DATABASE, "postgresql", "PostgreSQL", None),
    ];
    let mut relations = vec![uses(
        "ruby-app:.",
        "database:postgresql",
        FactKind::Package,
        Some("pg"),
    )];
    for at in 0..6 {
        let path = format!("app/controllers/c{at}_controller.rb");
        let mut own = file(&path, CONTROLLERS);
        let labels = ["GET /c{}/:id", "GET /c{}"];
        for label in labels.iter().take(if at == 0 { 2 } else { 1 }) {
            own.entry_points.push(EntryPoint {
                interface: Interface::Rest,
                label: label.replace("{}", &at.to_string()),
                place: Place::line("config/routes.rb", 2),
                page: None,
                pattern: String::new(),
            });
        }
        own.pages.push(Page {
            label: format!("c{at}/index.html.erb"),
            place: Place::file("app/views/c0/a.erb"),
            pattern: String::new(),
        });
        relations.push(uses(
            "route-file:config/routes.rb",
            own.name.as_str(),
            FactKind::RunsRoute,
            Some("GET /"),
        ));
        parts.push(own);
    }
    let first = "ruby-file:app/controllers/c0_controller.rb";
    relations.extend([
        uses(
            first,
            "ruby-file:app/models/room.rb",
            FactKind::Constant,
            Some("Room"),
        ),
        uses(
            first,
            "template-folder:app/views/c0",
            FactKind::ShowsPage,
            None,
        ),
    ]);
    made(parts, relations)
}

fn rails() -> CoreMap {
    let mut core = core(desk(), &[]);
    for (path, table) in [("room", "rooms"), ("guest", "guests")] {
        let own = [(table.to_owned(), Access::default())];
        let path = format!("app/models/{path}.rb");
        core.work.models.insert(path, own.into_iter().collect());
    }
    core.work.counts.insert(name("ruby-app:."), 2);
    core
}

fn drawn(core: &CoreMap, open: &str) -> LevelPlaces {
    let mut levels = made_levels(core, None).into_iter();
    let level = levels.find(|level| level.open == Some(name(open)));
    let level = level.expect("the level of the folder");
    let drawn = places(&level.page_picture(&core.map, "desk"));
    assert_eq!(problems(&drawn), Vec::<String>::new());
    drawn
}

fn text<'a>(drawn: &'a LevelPlaces, part: &str) -> &'a str {
    let part = name(part);
    let item = drawn.boxes.iter().find(|item| item.part == part);
    item.expect("the box").text.as_deref().unwrap_or("")
}

/// The words of the lines that show from one part, by the end of each line.
fn lines<'a>(drawn: &'a LevelPlaces, from: &str) -> Vec<(&'a str, &'a str)> {
    let from = name(from);
    let shown = drawn.lines.iter().filter(|line| !line.quiet);
    let own = shown.filter(|line| line.from == from);
    own.map(|line| {
        let word = line.word.as_ref().map_or("", |word| word.text.as_str());
        (line.to.as_str(), word)
    })
    .collect()
}

#[test]
fn a_controller_says_its_urls_and_the_database_the_tables_of_the_models_that_it_uses() {
    let drawn = drawn(&rails(), CONTROLLERS);
    let first = "ruby-file:app/controllers/c0_controller.rb";
    assert_eq!(text(&drawn, first), "/c0 +1");
    let second = "ruby-file:app/controllers/c1_controller.rb";
    assert_eq!(text(&drawn, second), "GET /c1/:id");
    // The file with the routes has its name and its number, not its folder.
    assert_eq!(text(&drawn, "route-file:config/routes.rb"), "7 URLs");
    assert_eq!(text(&drawn, "ruby-file:app/models/room.rb"), "table rooms");
    assert_eq!(text(&drawn, "database:postgresql"), "1 of 2 tables\nrooms");
    // Templates have no part each: their folder counts them.
    assert_eq!(text(&drawn, "template-folder:app/views/c0"), "2 files");
}

#[test]
fn the_routes_of_many_files_have_one_line_and_so_have_the_models_to_the_database() {
    let core = rails();
    let config = drawn(&core, "config-folder:config");
    let routes = lines(&config, "route-file:config/routes.rb");
    assert_eq!(routes, [(CONTROLLERS, "runs")]);
    // The card and Impact still have each controller (D1097).
    let kept = config.lines.iter().filter(|line| line.quiet);
    let kept = kept.filter(|line| line.to.as_str().contains("controllers/c"));
    assert_eq!(kept.count(), 6);
    let models = drawn(&core, "ruby-folder:app/models");
    let store = ("database:postgresql", "reads and writes");
    assert_eq!(lines(&models, "ruby-folder:app/models"), [store]);
    assert_eq!(lines(&models, "ruby-file:app/models/room.rb"), []);
}

#[test]
fn the_models_of_the_readers_are_the_tables_of_their_files() {
    let mut facts = crate::run::ReaderFacts {
        reader: ikarita_model::ReaderId::Ruby,
        facts: ikarita_model::Facts::default(),
    };
    facts.facts.model_tables.push(ModelTable {
        path: "app/models/room.rb".to_owned(),
        table: "rooms".to_owned(),
    });
    let work = crate::request::work::work(&[facts]);
    assert!(work.models["app/models/room.rb"].contains_key("rooms"));
}

#[test]
fn the_database_is_beside_a_tall_folder_and_the_path_is_never_cut() {
    let core = rails();
    let models = drawn(&core, "ruby-folder:app/models");
    let place = |part: &str| {
        let part = name(part);
        let item = models.boxes.iter().find(|item| item.part == part);
        let item = item.expect("the box");
        (item.x.value(), item.y.value())
    };
    // A small picture has its database below, as the first picture.
    let (database, last) = (
        place("database:postgresql"),
        place("ruby-file:app/models/room.rb"),
    );
    assert!(database.1 > last.1);
    assert!(models.path.iter().all(|item| item.x.value() > 0.0));

    // Beside a tall folder with nothing at its right, it is at the right.
    let mut map = desk();
    let base = "ruby-folder:app/models";
    for at in 0..12 {
        let path = format!("app/models/m{at:02}.rb");
        map.parts.push(file(&path, base));
    }
    let mut tall = super::changed::core(made(map.parts, map.relations), &[]);
    for at in 0..12 {
        let own = [(format!("table_{at}"), Access::default())];
        let path = format!("app/models/m{at:02}.rb");
        tall.work.models.insert(path, own.into_iter().collect());
    }
    let tall = drawn(&tall, base);
    let find = |part: &str| tall.boxes.iter().find(|item| item.part == name(part));
    let database = find("database:postgresql").expect("the database");
    let frame = tall.frame.as_ref().expect("the frame");
    assert!(database.x.value() > frame.x.value() + frame.width.value());
}

#[test]
fn a_database_with_most_lines_from_the_right_is_the_last_of_its_row() {
    use crate::levels::{Band, PictureBox};
    let item = |part: &str, outside: bool| PictureBox {
        part: name(part),
        band: Band::Store,
        removed: false,
        outside,
    };
    let (database, service) = (item("database:mysql", false), item("service:chat", true));
    let end = 100;
    let last = |boxes: &[&PictureBox], lines: Vec<i32>| {
        let (one, other) = (database.part.clone(), service.part.clone());
        let mut middles = [(&one, lines), (&other, vec![300])].into_iter().collect();
        crate::request::outside::stores_last(boxes, &mut middles, end);
        middles[&one] == [301]
    };
    let both = [&database, &service];
    assert!(last(&both, vec![40, 200, 220]));
    assert!(!last(&both, vec![40, 60, 200]));
    // One box alone keeps its place.
    assert!(!last(&[&database], vec![200, 220]));
}
