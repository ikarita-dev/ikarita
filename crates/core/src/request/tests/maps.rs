//! Two made maps: a shop in the folders of CakePHP and of Laravel, with a
//! number of more folders.

use ikarita_model::{
    CONFIG_FOLDER, EntryPoint, Fact, FactKind, FactName, Found, Interface, Map, Part, PartKind,
    Place, ROUTE_FILE, Relation, Role, STATIC_FOLDER, Station, TEMPLATE_FOLDER,
};

use crate::tests::kinds::map_part;
use crate::tests::name;

const APP: PartKind = PartKind::new("php-app", Role::App, "CakePHP app");
const FOLDER: PartKind = PartKind::new("php-folder", Role::Inside, "folder");
const FILE: PartKind = PartKind::new("php-file", Role::Inside, "PHP file");
const DATABASE: PartKind = PartKind::new("database", Role::Data, "MySQL database");

pub(super) fn part(kind: &PartKind, path: &str, label: &str, parent: Option<&str>) -> Part {
    let code = if [FILE.value, "route-file"].contains(&kind.value) {
        Place::file(path)
    } else if path == "." {
        Place::file("composer.json")
    } else {
        Place::file(&format!("{path}/x.php"))
    };
    map_part(&format!("{}:{path}", kind.value), kind, label, parent, code)
}

pub(super) fn at(mut part: Part, station: Station) -> Part {
    part.stations = vec![station];
    part
}

pub(super) fn files(mut part: Part, list: &[&str]) -> Part {
    part.files = list.iter().map(|file| (*file).to_owned()).collect();
    part.facts = vec![Fact {
        name: FactName::Files,
        value: format!("{} .php", list.len()),
    }];
    part
}

pub(super) fn uses(from: &str, to: &str, fact: FactKind, item: Option<&str>) -> Relation {
    Relation {
        from: name(from),
        to: name(to),
        exact: fact.is_exact(),
        found: vec![Found {
            fact,
            place: Place::line("x.php", 1),
            name: item.map(str::to_owned),
        }],
    }
}

pub(super) fn made(parts: Vec<Part>, relations: Vec<Relation>) -> Map {
    let mut map = Map {
        format: ikarita_model::FORMAT,
        parts,
        relations,
        not_looked_for: vec![ikarita_model::NotLookedFor {
            text: "SQL tables".to_owned(),
            place: None,
        }],
        left_out: Vec::new(),
        not_read: Vec::new(),
    };
    let declared = crate::request::Declared::new([].iter());
    crate::request::add_urls(&mut map, &declared);
    map.sort();
    map
}

/// A shop in the folders of CakePHP, with `count` more folders in `src/`
/// and in `templates/`.
pub(super) fn cake(count: usize) -> Map {
    let app = "php-app:.";
    let src = "php-folder:src";
    let mut controller = part(
        &FILE,
        "src/Controller/Orders.php",
        "Orders.php",
        Some("php-folder:src/Controller"),
    );
    controller.entry_points = ["/", "/orders", "/orders/{id}"]
        .iter()
        .map(|path| EntryPoint {
            page: None,
            interface: Interface::Rest,
            label: format!("GET {path}"),
            pattern: "cakephp-route".to_owned(),
            place: Place::line("src/Controller/Orders.php", 9),
        })
        .collect();
    let mut parts = vec![
        part(&APP, ".", "shop", None),
        files(
            part(&CONFIG_FOLDER, "config", "config", Some(app)),
            &[
                "config/app.php",
                "config/paths.php",
                "config/schema/orders.sql",
            ],
        ),
        at(
            part(
                &ROUTE_FILE,
                "config/routes.php",
                "routes.php",
                Some("config-folder:config"),
            ),
            Station::WayIn,
        ),
        part(&FOLDER, "src", "src", Some(app)),
        at(
            part(&FOLDER, "src/Controller", "Controller", Some(src)),
            Station::Answer,
        ),
        controller,
        at(
            part(&FOLDER, "src/Model", "Model", Some(src)),
            Station::Data,
        ),
        part(
            &FILE,
            "src/Model/Order.php",
            "Order.php",
            Some("php-folder:src/Model"),
        ),
        part(&FOLDER, "src/Mailer", "Mailer", Some(src)),
        at(
            files(
                part(&TEMPLATE_FOLDER, "templates", "templates", Some(app)),
                &[],
            ),
            Station::Page,
        ),
        files(
            part(
                &TEMPLATE_FOLDER,
                "templates/email",
                "email",
                Some("template-folder:templates"),
            ),
            &["templates/email/a.php"],
        ),
        at(
            files(
                part(&STATIC_FOLDER, "webroot", "webroot", Some(app)),
                &["webroot/a.js"],
            ),
            Station::Browser,
        ),
    ];
    let mut store = part(&DATABASE, "mysql", "MySQL", None);
    store.code = Place::line("src/Model/Order.php", 3);
    store.facts = vec![Fact {
        name: FactName::Schema,
        value: "config/app.php".to_owned(),
    }];
    parts.push(store);
    let mut relations = vec![
        uses(
            "route-file:config/routes.php",
            "php-file:src/Controller/Orders.php",
            FactKind::RunsRoute,
            Some("GET /"),
        ),
        uses(
            "php-file:src/Controller/Orders.php",
            "php-file:src/Model/Order.php",
            FactKind::ClassName,
            Some("Order"),
        ),
        uses(
            "php-file:src/Model/Order.php",
            "php-file:src/Controller/Orders.php",
            FactKind::ClassName,
            Some("Orders"),
        ),
        uses(
            "php-file:src/Model/Order.php",
            "database:mysql",
            FactKind::Package,
            Some("cakephp/cakephp"),
        ),
        uses(
            "php-folder:src/Mailer",
            "template-folder:templates/email",
            FactKind::SendsMail,
            Some("email/a.php"),
        ),
        uses(
            "template-folder:templates/email",
            "static-folder:webroot",
            FactKind::LoadsScript,
            Some("a.js"),
        ),
    ];
    for number in 0..count {
        let folder = format!("src/Folder{number:03}");
        let pages = format!("templates/Pages{number:03}");
        parts.push(part(&FOLDER, &folder, &folder[4..], Some(src)));
        parts.push(files(
            part(
                &TEMPLATE_FOLDER,
                &pages,
                &pages[10..],
                Some("template-folder:templates"),
            ),
            &[&format!("{pages}/a.php")],
        ));
        let folder = format!("php-folder:{folder}");
        relations.push(uses(
            "php-file:src/Controller/Orders.php",
            &format!("template-folder:{pages}"),
            FactKind::ShowsPage,
            Some("a.php"),
        ));
        relations.push(uses(
            "php-file:src/Controller/Orders.php",
            &folder,
            FactKind::ClassName,
            Some("F"),
        ));
        relations.push(uses(
            &folder,
            "php-file:src/Model/Order.php",
            FactKind::ClassName,
            Some("Order"),
        ));
        relations.push(uses(
            &folder,
            "config-folder:config",
            FactKind::UsesSetting,
            Some("config/app.php"),
        ));
    }
    made(parts, relations)
}

/// The folders of Laravel: the controllers are two folders deep.
pub(super) fn laravel(count: usize) -> Map {
    let app = "php-app:.";
    let http = "php-folder:app/Http";
    let mut parts = vec![
        part(&APP, ".", "shop", None),
        files(
            part(&CONFIG_FOLDER, "config", "config", Some(app)),
            &["config/app.php"],
        ),
        at(
            part(&ROUTE_FILE, "routes", "routes", Some(app)),
            Station::WayIn,
        ),
        part(&FOLDER, "app", "app", Some(app)),
        part(&FOLDER, "app/Http", "Http", Some("php-folder:app")),
        part(&FOLDER, "app/Http/Middleware", "Middleware", Some(http)),
        at(
            part(&FOLDER, "app/Http/Controllers", "Controllers", Some(http)),
            Station::Answer,
        ),
        at(
            part(&FOLDER, "app/Models", "Models", Some("php-folder:app")),
            Station::Data,
        ),
        part(&FOLDER, "resources", "resources", Some(app)),
        part(&FOLDER, "resources/js", "js", Some("php-folder:resources")),
        at(
            files(
                part(
                    &TEMPLATE_FOLDER,
                    "resources/views",
                    "views",
                    Some("php-folder:resources"),
                ),
                &["resources/views/a.php"],
            ),
            Station::Page,
        ),
        files(
            part(
                &TEMPLATE_FOLDER,
                "resources/views/orders",
                "orders",
                Some("template-folder:resources/views"),
            ),
            &["resources/views/orders/a.php"],
        ),
        at(
            files(
                part(&STATIC_FOLDER, "public", "public", Some(app)),
                &["public/a.js"],
            ),
            Station::Browser,
        ),
        part(&FOLDER, "tools", "tools", Some(app)),
    ];
    let controllers = "php-folder:app/Http/Controllers";
    let mut relations = vec![
        uses(
            "route-file:routes",
            controllers,
            FactKind::RunsRoute,
            Some("GET /"),
        ),
        uses(
            controllers,
            "php-folder:app/Models",
            FactKind::ClassName,
            Some("Order"),
        ),
        uses(
            controllers,
            "template-folder:resources/views/orders",
            FactKind::ShowsPage,
            Some("orders/a.php"),
        ),
        uses(
            "template-folder:resources/views",
            "static-folder:public",
            FactKind::LoadsScript,
            Some("a.js"),
        ),
    ];
    for number in 0..count {
        let folder = format!("app/Folder{number:03}");
        parts.push(part(&FOLDER, &folder, &folder[4..], Some("php-folder:app")));
        relations.push(uses(
            controllers,
            &format!("php-folder:{folder}"),
            FactKind::ClassName,
            Some("F"),
        ));
    }
    made(parts, relations)
}
