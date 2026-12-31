//! The pictures of a Laravel app whose pages and routes show components of
//! Livewire (33i, "Laravel"): the components answer beside the controllers.

use ikarita_core::LevelPlaces;

use super::request_rust::{head, of, pictures, rows};

const LIVEWIRE: &str = "php-folder:app/Http/Livewire";
const VIEWS: &str = "template-folder:resources/views";

/// The words of the lines that show from one box to another.
fn words(places: &LevelPlaces, from: &str, to: &str) -> Vec<String> {
    let lines = places.lines.iter().filter(|line| !line.quiet);
    let own = lines.filter(|line| line.from.as_str() == from && line.to.as_str() == to);
    let word = |line: &ikarita_core::LinePlace| {
        let word = line.word.as_ref();
        word.map_or_else(String::new, |word| word.text.clone())
    };
    own.map(word).collect()
}

#[test]
fn a_page_shows_the_components_and_they_ask_the_models() {
    let all = pictures("php-laravel-livewire-2");
    let (_, first) = of(&all, "php-app:.");
    assert_eq!(words(first, VIEWS, LIVEWIRE), ["shows"]);
    assert_eq!(words(first, LIVEWIRE, VIEWS), ["shows"]);
    assert_eq!(words(first, "route-file:routes", LIVEWIRE), ["runs"]);
    assert_eq!(words(first, LIVEWIRE, "php-folder:app/Models"), ["asks"]);
}

#[test]
fn a_component_that_only_a_page_shows_says_its_tables() {
    let all = pictures("php-laravel-livewire-2");
    let (level, places) = of(&all, LIVEWIRE);
    assert_eq!(head(places), "Livewire components · 3 URLs · 2 inside");
    let request = level.request.as_ref().expect("the rows");
    let boats = request.items.iter().find(|item| item.name == "Boats/");
    let boats = boats.expect("the folder of the boats");
    assert_eq!(
        rows(&boats.items),
        ["Departures.php | reads and writes boats"]
    );
    let inside = request.inside.as_ref().expect("the sides");
    // What a folder has is not what the open one uses.
    let right = rows(&inside.right);
    let views = right
        .iter()
        .any(|row| row == "resources/views/ | has 7 files");
    assert!(views, "{right:?}");
}
