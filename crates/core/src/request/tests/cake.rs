//! The picture of an open folder (33i) in a CakePHP app: one line and one
//! word for the lines that run together, and only words that the code says.

use ikarita_model::{
    CONFIG_FOLDER, EntryPoint, Fact, FactKind, FactName, Interface, Map, Part, PartKind, Place,
    ROUTE_FILE, Relation, Role, TEMPLATE_FOLDER,
};

use super::changed::core;
use super::maps::{files, made, part, uses};
use crate::build::CoreMap;
use crate::change::made_levels;
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::request::work::Access;
use crate::tests::name;

const APP: PartKind = PartKind::new("php-app", Role::App, "CakePHP app");
const FOLDER: PartKind = PartKind::new("php-folder", Role::Inside, "folder");
const FILE: PartKind = PartKind::new("php-file", Role::Inside, "PHP file");
const MYSQL: PartKind = PartKind::new("database", Role::Data, "MySQL database");

const CONTROLLERS: &str = "php-folder:src/Controller";
const TABLES: &str = "php-folder:src/Model/Table";
const SERVICES: &str = "php-folder:src/Services";
const ROUTES: &str = "route-file:config/routes.php";
const DATABASE: &str = "database:mysql";

fn file(path: &str) -> Part {
    let (folder, label) = path.rsplit_once('/').expect("a folder");
    let parent = format!("php-folder:{folder}");
    part(&FILE, path, label, Some(&parent))
}

fn php(path: &str) -> String {
    format!("php-file:{path}")
}

fn controller(at: usize) -> String {
    format!("src/Controller/C{at}Controller.php")
}

fn to_database(path: &str) -> Relation {
    uses(
        &php(path),
        DATABASE,
        FactKind::Package,
        Some("cakephp/cakephp"),
    )
}

/// A CakePHP app with `count` controllers, two tables and two services.
fn garden(count: usize) -> Map {
    let root = Some("php-app:.");
    let mut routes = part(
        &ROUTE_FILE,
        "config/routes.php",
        "routes.php",
        Some("config-folder:config"),
    );
    routes.facts.push(Fact {
        name: FactName::Urls,
        value: "9".to_owned(),
    });
    let mut database = part(&MYSQL, "mysql", "MySQL", None);
    // The place of the database is the file of a table.
    database.code = Place::line("src/Model/Table/BedsTable.php", 5);
    let mut parts = vec![
        part(&APP, ".", "garden", None),
        part(&CONFIG_FOLDER, "config", "config", root),
        routes,
        part(&FOLDER, "src", "src", root),
        part(
            &FOLDER,
            "src/Controller",
            "Controller",
            Some("php-folder:src"),
        ),
        part(&FOLDER, "src/Model", "Model", Some("php-folder:src")),
        part(
            &FOLDER,
            "src/Model/Table",
            "Table",
            Some("php-folder:src/Model"),
        ),
        part(
            &FOLDER,
            "src/Model/Entity",
            "Entity",
            Some("php-folder:src/Model"),
        ),
        part(&FOLDER, "src/Services", "Services", Some("php-folder:src")),
        file("src/Model/Table/BedsTable.php"),
        file("src/Model/Table/PlantsTable.php"),
        file("src/Model/Entity/Bed.php"),
        file("src/Services/Rain.php"),
        file("src/Services/Sun.php"),
        database,
    ];
    let mut relations = vec![
        to_database("src/Model/Table/BedsTable.php"),
        to_database("src/Model/Table/PlantsTable.php"),
        to_database("src/Model/Entity/Bed.php"),
    ];
    for at in 0..count {
        let path = controller(at);
        let mut own = file(&path);
        own.entry_points.push(EntryPoint {
            interface: Interface::Rest,
            label: format!("ANY /c{at}"),
            place: Place::line(&path, 9),
            page: None,
            pattern: "cakephp-route".to_owned(),
        });
        parts.push(own);
        relations.push(uses(
            ROUTES,
            &php(&path),
            FactKind::RunsRoute,
            Some("ANY /c"),
        ));
    }
    made(parts, relations)
}

fn cake(map: Map) -> CoreMap {
    let mut core = core(map, &[]);
    for (path, table) in [("Beds", "beds"), ("Plants", "plants")] {
        let own = [(table.to_owned(), Access::default())];
        let path = format!("src/Model/Table/{path}Table.php");
        core.work.models.insert(path, own.into_iter().collect());
    }
    core.work.counts.insert(name("php-app:."), 2);
    core
}

fn drawn(core: &CoreMap, open: &str) -> LevelPlaces {
    let mut levels = made_levels(core, None).into_iter();
    let level = levels.find(|level| level.open == Some(name(open)));
    let level = level.expect("the level of the folder");
    let drawn = places(&level.page_picture(&core.map, "garden"));
    assert_eq!(problems(&drawn), Vec::<String>::new());
    drawn
}

fn text<'a>(drawn: &'a LevelPlaces, part: &str) -> &'a str {
    let part = name(part);
    let item = drawn.boxes.iter().find(|item| item.part == part);
    item.expect("the box").text.as_deref().unwrap_or("")
}

/// The lines that show, with their words.
fn lines(drawn: &LevelPlaces) -> Vec<(&str, &str, &str)> {
    let shown = drawn.lines.iter().filter(|line| !line.quiet);
    shown
        .map(|line| {
            let word = line.word.as_ref().map_or("", |word| word.text.as_str());
            (line.from.as_str(), line.to.as_str(), word)
        })
        .collect()
}

/// The boxes where a request comes in; `None` is the folder itself.
fn ways_in(drawn: &LevelPlaces) -> Vec<Option<&str>> {
    let first = drawn.request.iter();
    let all = first.flat_map(|own| std::iter::once(own).chain(&own.others));
    all.filter(|own| !own.path.is_empty())
        .map(|own| own.part.as_ref().map(ikarita_model::StableName::as_str))
        .collect()
}

#[test]
fn the_routes_run_the_controllers_and_the_request_enters_at_the_routes() {
    let core = cake(garden(6));
    let own = drawn(&core, CONTROLLERS);
    assert_eq!(text(&own, ROUTES), "9 URLs");
    assert_eq!(text(&own, &php(&controller(1))), "/c1");
    assert_eq!(lines(&own), [(ROUTES, CONTROLLERS, "runs")]);
    assert_eq!(ways_in(&own), [Some(ROUTES)]);
    // The same file has the request when its own folder is open.
    let config = drawn(&core, "config-folder:config");
    assert_eq!(ways_in(&config), [Some(ROUTES)]);
}

#[test]
fn a_row_with_a_line_to_the_database_says_it() {
    let mut map = garden(2);
    map.relations.push(to_database(&controller(0)));
    let own = drawn(&cake(made(map.parts, map.relations)), CONTROLLERS);
    let first = php(&controller(0));
    assert_eq!(text(&own, &first), "/c0 · asks the database");
    // The row has the word, and the line has none.
    assert!(lines(&own).contains(&(&first, DATABASE, "")));
}

#[test]
fn the_tables_have_one_line_and_each_table_is_on_the_database() {
    let core = cake(garden(1));
    let own = drawn(&core, TABLES);
    assert_eq!(
        text(&own, &php("src/Model/Table/BedsTable.php")),
        "table beds"
    );
    assert_eq!(text(&own, DATABASE), "2 of 2 tables\nbeds\nplants");
    assert_eq!(lines(&own), [(TABLES, DATABASE, "reads and writes")]);
}

#[test]
fn a_file_does_not_ask_the_table_of_the_file_that_the_database_names() {
    let own = drawn(&cake(garden(1)), "php-folder:src/Model/Entity");
    let entity = php("src/Model/Entity/Bed.php");
    assert_eq!(text(&own, &entity), "asks the database");
    assert_eq!(text(&own, DATABASE), "");
    assert_eq!(lines(&own), [(entity.as_str(), DATABASE, "")]);
}

#[test]
fn the_few_lines_against_the_flow_are_one_line() {
    let mut map = garden(6);
    let mut use_of = |from: &str, to: &str| {
        let own = uses(&php(from), &php(to), FactKind::Constant, Some("X"));
        map.relations.push(own);
    };
    for at in 0..6 {
        use_of(&controller(at), "src/Services/Rain.php");
        use_of(&controller(at), "src/Services/Sun.php");
    }
    use_of("src/Services/Rain.php", &controller(0));
    use_of("src/Services/Sun.php", &controller(0));
    let own = drawn(&cake(made(map.parts, map.relations)), SERVICES);
    let shown = lines(&own);
    let back = shown.iter().filter(|line| line.1.contains("Controller"));
    let back: Vec<&str> = back.map(|line| line.0).collect();
    assert_eq!(back, [SERVICES]);
    // The card keeps each of them.
    let first = name(&php(&controller(0)));
    let kept = own.lines.iter().filter(|line| line.to == first);
    assert_eq!(kept.filter(|line| line.quiet).count(), 2);
}

#[test]
fn the_class_of_a_plugin_with_routes_says_it_and_the_request_enters_there() {
    let mut map = garden(1);
    let plugin = "plugins/Seeds/src/SeedsPlugin.php";
    let answer = "plugins/Seeds/src/Controller/PacketsController.php";
    let root = Some("php-app:.");
    map.parts.extend([
        part(&FOLDER, "plugins", "plugins", root),
        part(
            &FOLDER,
            "plugins/Seeds",
            "Seeds",
            Some("php-folder:plugins"),
        ),
        part(
            &FOLDER,
            "plugins/Seeds/src",
            "src",
            Some("php-folder:plugins/Seeds"),
        ),
        part(
            &FOLDER,
            "plugins/Seeds/src/Controller",
            "Controller",
            Some("php-folder:plugins/Seeds/src"),
        ),
        file(plugin),
        file(answer),
        // The map does not know how many files this folder has.
        files(
            part(
                &TEMPLATE_FOLDER,
                "plugins/Seeds/templates",
                "templates",
                Some("php-folder:plugins/Seeds"),
            ),
            &[],
        ),
    ]);
    let runs = uses(
        &php(plugin),
        &php(answer),
        FactKind::RunsRoute,
        Some("ANY /seeds"),
    );
    map.relations.push(runs);
    let core = cake(made(map.parts, map.relations));
    let own = drawn(&core, "php-folder:plugins/Seeds/src");
    assert_eq!(text(&own, &php(plugin)), "has routes");
    assert_eq!(ways_in(&own), [Some(php(plugin).as_str())]);
    let below = drawn(&core, "php-folder:plugins/Seeds/src/Controller");
    assert_eq!(text(&below, &php(plugin)), "has routes");
    let seeds = drawn(&core, "php-folder:plugins/Seeds");
    assert_eq!(text(&seeds, "template-folder:plugins/Seeds/templates"), "");
}
