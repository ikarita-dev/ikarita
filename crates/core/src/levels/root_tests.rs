//! The texts of the pictures of an App in the root folder (D430, D436): its
//! step has its kind word when the label is the name of the repository, and
//! the head does not repeat a label that the kind word ends with.

use ikarita_model::{Map, Place};

use super::folders::part_folder;
use super::{Level, page_levels};
use crate::tests::maps::MapMaker;

/// A Rails app in the root folder, whose label the page gave the name of
/// the repository (D427), with `app` and `app/models` inside, and a Go
/// module in `cli`. The core knows no kind: the kinds of the tests stand
/// in for the kinds of Ruby.
fn rails_root() -> Map {
    MapMaker::new()
        .tops(&["go-module:.", "go-module:cli"])
        .inside("go-module:.", &["go-package:app"])
        .inside("go-package:app", &["go-package:app/models"])
        .inside("go-package:app/models", &["module:user"])
        .with("go-module:.", |part| {
            "shop".clone_into(&mut part.label);
            "Rails app".clone_into(&mut part.word);
            part.code = Place::file("config/application.rb");
        })
        .with("go-package:app", |part| {
            part.code = Place::file("app/models/user.rb");
        })
        .with("go-package:app/models", |part| {
            "models".clone_into(&mut part.label);
            "Rails models".clone_into(&mut part.word);
            part.code = Place::file("app/models/user.rb");
        })
        .with("go-module:cli", |part| {
            part.code = Place::file("cli/go.mod")
        })
        .build()
}

fn texts(map: &Map, all: &[Level], open: Option<&str>) -> (Vec<String>, String) {
    let level = all
        .iter()
        .find(|level| level.open.as_ref().map(|name| name.as_str()) == open)
        .unwrap_or_else(|| panic!("no level {open:?}"));
    let picture = level.page_picture(map, "shop");
    let path = picture.path.iter().map(|item| item.text.clone()).collect();
    (path, picture.head.unwrap_or_default())
}

#[test]
fn the_folder_of_a_rails_app_is_the_folder_above_config() {
    let map = rails_root();
    let app = map
        .parts
        .iter()
        .find(|part| part.name.as_str() == "go-module:.");
    assert_eq!(app.map(part_folder), Some(Vec::new()));
    let mut nested = map.parts[0].clone();
    nested.name = ikarita_model::StableName::from_text("go-module:web");
    nested.code = Place::file("web/config/application.rb");
    assert_eq!(part_folder(&nested), ["web"]);
}

#[test]
fn a_rails_app_with_the_name_of_the_repository_shows_its_kind_word() {
    let map = rails_root();
    let all = page_levels(&map, None);
    let shop = || "shop".to_owned();
    assert_eq!(texts(&map, &all, None).0, [shop()]);
    assert_eq!(
        texts(&map, &all, Some("go-module:.")),
        (
            vec![shop(), "Rails app shop".to_owned()],
            "Rails app shop · 1 inside".to_owned()
        )
    );
    assert_eq!(
        texts(&map, &all, Some("go-package:app")).0,
        [shop(), "Rails app shop".to_owned(), "app".to_owned()]
    );
}

#[test]
fn the_head_does_not_repeat_a_label_that_the_kind_word_ends_with() {
    let map = rails_root();
    let all = page_levels(&map, None);
    assert_eq!(
        texts(&map, &all, Some("go-package:app/models")),
        (
            ["shop", "Rails app shop", "app", "models"]
                .map(str::to_owned)
                .to_vec(),
            "Rails models · 1 inside".to_owned()
        )
    );
}

/// Two Apps in the root folder: the Rails app keeps its own step, and its
/// step shows its kind word, because its label is the name of the
/// repository (D436).
#[test]
fn a_rails_app_beside_another_app_in_the_root_folder_keeps_its_step() {
    let mut map = rails_root();
    let mut other = map.parts[0].clone();
    other.name = ikarita_model::StableName::from_text("crate:.");
    "shop-tool".clone_into(&mut other.label);
    "crate".clone_into(&mut other.word);
    other.code = Place::file("Cargo.toml");
    map.parts.push(other);
    map.parts.sort_by(|a, b| a.name.cmp(&b.name));
    let all = page_levels(&map, None);
    assert_eq!(
        texts(&map, &all, Some("go-module:.")).0,
        ["shop".to_owned(), "Rails app shop".to_owned()]
    );
    assert_eq!(
        texts(&map, &all, Some("go-package:app")).0,
        [
            "shop".to_owned(),
            "Rails app shop".to_owned(),
            "app".to_owned()
        ]
    );
}
