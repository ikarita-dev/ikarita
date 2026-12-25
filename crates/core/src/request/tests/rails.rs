//! The picture of a Rails app (33f): the pages are in the same folder as the
//! controllers, and the words say the tables and the services.

use std::collections::BTreeMap;

use ikarita_model::{
    CONFIG_FOLDER, FactKind, Map, PartKind, Place, ROUTE_FILE, Role, STATIC_FOLDER, StableName,
    Station, Stop, TEMPLATE_FOLDER, TableAccess, TableFact,
};

use super::super::data::{tables, with_data};
use super::changed::core;
use super::maps::{at, files, made, part, uses};
use crate::levels::{Level, page_home, page_levels};
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::run::ReaderFacts;
use crate::tests::name;

const APP: PartKind = PartKind::new("ruby-app", Role::App, "Rails app");
const FOLDER: PartKind = PartKind::new("ruby-folder", Role::Inside, "folder");
const FILE: PartKind = PartKind::new("ruby-file", Role::Inside, "Ruby file");
const DATABASE: PartKind = PartKind::new("database", Role::Data, "PostgreSQL database");
const MAIL: PartKind = PartKind::new("service", Role::Outside, "e-mail server");
const PAYMENT: PartKind = PartKind::new("service", Role::Outside, "payment service");

const CONTROLLERS: &str = "ruby-folder:app/controllers";
const MODELS: &str = "ruby-folder:app/models";

/// A Rails app with `count` more folders in `app/` and in `app/views/`.
fn rails(count: usize) -> Map {
    let (root, app) = ("ruby-app:.", "ruby-folder:app");
    let folder = |path: &str| part(&FOLDER, path, &path[4..], Some(app));
    let mut parts = vec![
        part(&APP, ".", "desk", None),
        files(
            part(&CONFIG_FOLDER, "config", "config", Some(root)),
            &["config/database.yml"],
        ),
        at(
            part(
                &ROUTE_FILE,
                "config/routes.rb",
                "routes.rb",
                Some("config-folder:config"),
            ),
            Station::WayIn,
        ),
        part(&FOLDER, "app", "app", Some(root)),
        at(folder("app/controllers"), Station::Answer),
        at(folder("app/models"), Station::Data),
        part(&FILE, "app/models/room.rb", "room.rb", Some(MODELS)),
        part(&FILE, "app/models/guest.rb", "guest.rb", Some(MODELS)),
        folder("app/mailers"),
        folder("app/services"),
        at(
            files(part(&TEMPLATE_FOLDER, "app/views", "views", Some(app)), &[]),
            Station::Page,
        ),
        files(
            part(
                &TEMPLATE_FOLDER,
                "app/views/mailer",
                "mailer",
                Some("template-folder:app/views"),
            ),
            &["app/views/mailer/a.erb"],
        ),
        at(
            files(
                part(&STATIC_FOLDER, "app/assets", "assets", Some(app)),
                &["app/assets/a.js"],
            ),
            Station::Browser,
        ),
        part(&DATABASE, "postgresql", "PostgreSQL", None),
        part(&MAIL, "smtp", "SMTP", None),
        part(&PAYMENT, "stripe", "Stripe", None),
    ];
    for own in parts.iter_mut().filter(|own| own.parent.is_none()) {
        if own.role != Role::App {
            own.code = Place::line("Gemfile", 3);
        }
    }
    for own in parts
        .iter_mut()
        .filter(|own| own.kind.as_str() == FILE.value)
    {
        own.code = Place::file(own.name.key());
    }
    let views = "template-folder:app/views/mailer";
    let mut relations = vec![
        uses(
            "route-file:config/routes.rb",
            CONTROLLERS,
            FactKind::RunsRoute,
            Some("GET /"),
        ),
        uses(
            CONTROLLERS,
            "ruby-file:app/models/room.rb",
            FactKind::Constant,
            Some("Room"),
        ),
        uses(
            CONTROLLERS,
            "ruby-file:app/models/guest.rb",
            FactKind::Constant,
            Some("Guest"),
        ),
        uses(
            "ruby-folder:app/services",
            "ruby-file:app/models/room.rb",
            FactKind::Constant,
            Some("Room"),
        ),
        uses(
            "ruby-file:app/models/room.rb",
            "database:postgresql",
            FactKind::Package,
            Some("activerecord"),
        ),
        uses(
            "ruby-folder:app/mailers",
            views,
            FactKind::SendsMail,
            Some("a.erb"),
        ),
        uses(
            "ruby-folder:app/mailers",
            "service:smtp",
            FactKind::Package,
            Some("actionmailer"),
        ),
        uses(
            "ruby-folder:app/services",
            "service:stripe",
            FactKind::Package,
            Some("stripe"),
        ),
        uses(
            "config-folder:config",
            "service:stripe",
            FactKind::Package,
            Some("stripe"),
        ),
        uses(
            views,
            "static-folder:app/assets",
            FactKind::LoadsScript,
            Some("a.js"),
        ),
    ];
    for number in 0..count {
        let own = format!("app/folder{number:03}");
        parts.push(folder(&own));
        relations.push(uses(
            CONTROLLERS,
            &format!("ruby-folder:{own}"),
            FactKind::Constant,
            Some("F"),
        ));
        let pages = format!("app/views/pages{number:03}");
        parts.push(files(
            part(
                &TEMPLATE_FOLDER,
                &pages,
                &pages[10..],
                Some("template-folder:app/views"),
            ),
            &[&format!("{pages}/a.erb")],
        ));
        relations.push(uses(
            CONTROLLERS,
            &format!("template-folder:{pages}"),
            FactKind::ShowsPage,
            Some("a.erb"),
        ));
    }
    made(parts, relations)
}

fn facts(sure: bool) -> Vec<ReaderFacts> {
    let mut own = ReaderFacts {
        reader: ikarita_model::ReaderId::Ruby,
        facts: ikarita_model::Facts::default(),
    };
    let fact = |model: &str, table: &str, access, sure| TableFact {
        from: Stop::file(&format!("app/models/{model}.rb")),
        table: table.to_owned(),
        access,
        sure,
        place: Place::line(&format!("app/models/{model}.rb"), 1),
    };
    own.facts.tables = vec![
        fact("guest", "guests", TableAccess::Read, true),
        fact("room", "rooms", TableAccess::Read, true),
        fact("room", "rooms", TableAccess::Write, true),
        fact("room", "old_rooms", TableAccess::Read, sure),
    ];
    vec![own]
}

fn level(map: &Map, tables: &BTreeMap<StableName, Vec<String>>) -> Level {
    let levels = with_data(page_levels(map, None), map, tables);
    let mut levels = levels.into_iter();
    levels
        .find(|level| level.open == Some(name("ruby-app:.")))
        .expect("the level of the App")
}

fn placed(map: &Map) -> LevelPlaces {
    let level = level(map, &tables(map, &facts(false)));
    places(&level.page_picture(map, "desk"))
}

fn text<'p>(placed: &'p LevelPlaces, part: &str) -> Option<&'p str> {
    let mut boxes = placed.boxes.iter();
    boxes.find(|item| item.part == name(part))?.text.as_deref()
}

#[test]
fn the_picture_keeps_each_rule_for_1_12_and_200_items() {
    for count in [1, 12, 200] {
        let map = rails(count);
        map.check().expect("map data");
        assert_eq!(
            problems(&placed(&map)),
            Vec::<String>::new(),
            "{count} items"
        );
    }
}

#[test]
fn the_pages_are_at_the_right_of_the_code_that_answers() {
    let drawn = placed(&rails(12));
    let rect = |part: &str| {
        let found = drawn.boxes.iter().find(|item| item.part == name(part));
        let own = found.unwrap_or_else(|| panic!("no box {part}"));
        (own.x.value(), own.y.value(), own.width.value())
    };
    let (controllers, models) = (rect(CONTROLLERS), rect(MODELS));
    let (views, assets) = (
        rect("template-folder:app/views"),
        rect("static-folder:app/assets"),
    );
    assert!(
        views.0 >= controllers.0 + controllers.2,
        "a column of its own"
    );
    assert_eq!((views.1, views.0), (controllers.1, assets.0));
    assert!(models.1 > controllers.1 && assets.1 > views.1);
    // The folders that hold the other work stay beside a full list of pages.
    assert!(rect("ruby-folder:app/mailers").1 > controllers.1);
    assert!(rect("ruby-folder:app/services").1 < models.1);
}

#[test]
fn the_words_say_the_tables_and_the_mail_server() {
    let drawn = placed(&rails(1));
    // The most used table is first; a name with no proof is not there.
    assert_eq!(text(&drawn, MODELS), Some("2 tables: rooms, guests"));
    assert_eq!(text(&drawn, "database:postgresql"), Some("2 tables"));
    assert_eq!(text(&drawn, "service:smtp"), Some("host in the settings"));
    let none = level(&rails(1), &BTreeMap::new());
    let drawn = places(&none.page_picture(&rails(1), "desk"));
    assert_eq!(text(&drawn, MODELS), Some("2 files"));
}

#[test]
fn the_line_to_a_service_starts_at_the_code_that_calls_it() {
    let drawn = placed(&rails(1));
    let word = |from: &str, to: &str| {
        let mut lines = drawn.lines.iter();
        let line = lines.find(|line| line.from == name(from) && line.to == name(to));
        let line = line.unwrap_or_else(|| panic!("no line {from} -> {to}"));
        (
            line.word.as_ref().map(|word| word.text.as_str()),
            line.quiet,
        )
    };
    let mailers = "ruby-folder:app/mailers";
    assert_eq!(
        word("ruby-folder:app/services", "service:stripe"),
        (Some("takes payments"), false)
    );
    assert_eq!(word("config-folder:config", "service:stripe"), (None, true));
    assert_eq!(
        word(mailers, "service:smtp"),
        (Some("sends e-mails"), false)
    );
    assert_eq!(
        word(mailers, "template-folder:app/views/mailer"),
        (None, true)
    );
    // The status line counts the lines that show.
    let level = level(&rails(1), &BTreeMap::new());
    let shown = drawn.lines.iter().filter(|line| !line.quiet).count();
    assert_eq!(level.facts.relations, shown);
}

/// The folder of the text of the e-mails is under `+N more`, and the map
/// knows no mail service: the line goes to the folder of the pages.
#[test]
fn the_e_mails_show_when_the_folder_of_their_text_has_no_box() {
    let mut map = rails(12);
    let smtp = name("service:smtp");
    map.parts.retain(|part| part.name != smtp);
    map.relations.retain(|relation| relation.to != smtp);
    let drawn = placed(&map);
    let hidden = name("template-folder:app/views/mailer");
    assert!(drawn.boxes.iter().all(|item| item.part != hidden));
    let mut lines = drawn.lines.iter().filter(|line| {
        line.from == name("ruby-folder:app/mailers")
            && line.word.as_ref().map(|word| word.text.as_str()) == Some("sends e-mails")
    });
    let line = lines.next().expect("the line of the e-mails");
    assert_eq!(line.to, name("template-folder:app/views"));
    assert!(!line.quiet && lines.next().is_none());
}

#[test]
fn the_page_starts_in_the_only_app_that_answers_in_the_root_folder() {
    let mut core = core(rails(1), &[]);
    let app = name("ruby-app:.");
    assert_eq!(page_home(&core), Some(app.clone()));
    // Beside a program that answers no request.
    let mut other = part(&APP, "tool", "tool", None);
    other.name = name("node-app:tool");
    core.map.parts.push(other);
    core.map.sort();
    core.tree.folders.insert(app.clone(), ".".to_owned());
    assert_eq!(page_home(&core), Some(app.clone()));
    // In a folder of the repository, the two are equal.
    core.tree.folders.insert(app, "web".to_owned());
    assert_eq!(page_home(&core), None);
}
