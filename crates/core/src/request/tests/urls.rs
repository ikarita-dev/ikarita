//! Each place with routes has the number of its own (33a, D1070).

use ikarita_model::{FactName, Map, Place, RouteStart};

use super::maps::cake;
use crate::request::head::urls_in;
use crate::request::{Declared, add_urls, urls_of_files};
use crate::run::ReaderFacts;
use crate::tests::name;
use crate::tree::TreeFacts;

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
