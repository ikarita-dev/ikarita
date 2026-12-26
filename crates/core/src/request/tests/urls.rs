//! Each place with routes has the number of its own (33a, D1070).

use ikarita_model::{FactName, Map, Place, RouteStart};

use super::maps::cake;
use crate::places::{checks::problems, places};
use crate::request::head::{add_urls_to, urls_in};
use crate::request::{Declared, add_urls, urls_of_files};
use crate::run::ReaderFacts;
use crate::tests::name;
use crate::tree::{TopFolder, TreeFacts};

const MAIN: &str = "config/routes.php";
const PLUGIN: &str = "plugins/Blog/config/routes.php";

fn start(path: &str, way_in: &str) -> RouteStart {
    RouteStart {
        owner: name("php-file:src/Controller/Orders.php"),
        label: format!("GET {path}"),
        place: Place::line(way_in, 1),
        way_in: way_in.to_owned(),
        through: Vec::new(),
        to: None,
    }
}

/// The number at the way in of the shop, whose three routes have these starts.
fn number(starts: &[RouteStart]) -> String {
    let mut map: Map = cake(1);
    for part in &mut map.parts {
        part.facts.retain(|fact| fact.name != FactName::Urls);
    }
    add_urls(&mut map, &Declared::new(starts.iter()));
    let mut facts = map.parts.iter().flat_map(|part| &part.facts);
    let own = facts.find(|fact| fact.name == FactName::Urls);
    own.expect("the number of the way in").value.clone()
}

#[test]
fn the_way_in_does_not_count_the_routes_of_a_plugin() {
    let plugin = [start("/orders", PLUGIN), start("/orders/{id}", PLUGIN)];
    // The route with no known file belongs to the way in.
    assert_eq!(number(&plugin), "1");
    // A route that both files declare counts at both.
    let both = [&plugin[..], &[start("/orders", MAIN)]].concat();
    assert_eq!(number(&both), "2");
    assert_eq!(number(&[]), "3");
}

#[test]
fn the_folder_of_the_plugins_has_the_number_of_its_own() {
    let own = ikarita_model::Facts {
        starts: vec![
            start("/orders", PLUGIN),
            start("/orders", "plugins/Shop/config/routes.php"),
            start("/orders/{id}", PLUGIN),
            start("/", MAIN),
        ],
        ..Default::default()
    };
    let mut all = [ReaderFacts {
        reader: ikarita_model::ReaderId::Php,
        facts: own,
    }];
    let facts = TreeFacts {
        urls: urls_of_files(&all),
        ..TreeFacts::default()
    };
    let text = |path: &str| urls_in(&facts, path);
    assert_eq!(text("plugins").as_deref(), Some("2 URLs"));
    assert_eq!(text("config").as_deref(), Some("1 URL"));
    assert_eq!(text("plug"), None);
    // The picture of 33c says itself what is in these folders.
    all[0].facts.can_reach = true;
    assert!(urls_of_files(&all).is_empty());
}

/// The folder of the framework keeps why it is quiet (D1074).
#[test]
fn a_quiet_folder_keeps_its_reason_beside_its_number() {
    let text = |text: &str, is_counted: bool| {
        let mut folder = TopFolder {
            path: "bootstrap".to_owned(),
            name: "bootstrap/".to_owned(),
            text: text.to_owned(),
            is_counted,
            part: None,
        };
        add_urls_to(&mut folder, "1 URL");
        assert!(folder.is_counted, "the box has more words than its row");
        folder.text
    };
    let app = text("part of the Laravel app", true);
    assert_eq!(app, "part of the Laravel app · 1 URL");
    assert_eq!(text("settings", false), "settings · 1 URL");
    // A number of URLs says more than a number of files.
    assert_eq!(text("214 parts inside", true), "1 URL");
}

/// The picture of the shop, whose folder of the tables declares URLs or not.
fn arrivals(declares: bool, count: usize) -> crate::places::LevelPlaces {
    let map = cake(count);
    let mut picture = super::level(&map, None).page_picture(&map, "shop");
    let request = picture.request.as_mut().expect("a request");
    let mut open: Vec<_> = request.items.iter_mut().collect();
    while let Some(item) = open.pop() {
        item.declares = declares && item.part.as_str() == "php-folder:src/Model";
        open.extend(&mut item.items);
    }
    places(&picture)
}

#[test]
fn a_request_also_comes_to_a_box_with_routes_of_its_own() {
    assert_eq!(arrivals(false, 1).request.expect("a line").others, []);
    for count in [1, 12, 40] {
        let drawn = arrivals(true, count);
        assert_eq!(problems(&drawn), Vec::<String>::new(), "{count} folders");
        let request = drawn.request.expect("the line to the way in");
        let [own] = &request.others[..] else {
            panic!("one more line");
        };
        let model = drawn
            .boxes
            .iter()
            .find(|item| item.part.as_str() == "php-folder:src/Model");
        assert_eq!(own.arrow.x, model.expect("the box").x);
        assert_eq!(own.part.as_ref(), Some(&name("php-folder:src/Model")));
        assert_eq!(own.word.text, "request");
        assert!(own.word.y.value() > request.word.y.value());
    }
}
