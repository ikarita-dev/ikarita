//! The change of a content folder (28a, "The files"; D507): a changed lesson, and a new page that shows the folder.

use ikarita_model::{Fact, FactName};

use super::tests::{js, read};
use crate::change::{PartChangeKind, change};

#[test]
fn a_changed_lesson_changes_only_the_content_folder() {
    let before = js(vec![read("content", false)]);
    let mut now = before.clone();
    for content in &mut now.contents {
        if content.part.as_str() == "content-folder:content" {
            content.files[0].sha256 = "other".to_owned();
            content.files.remove(2);
        }
    }
    let data = change(&now, &before);
    assert_eq!(data.parts.len(), 1);
    let item = &data.parts[0];
    assert_eq!(item.part.as_str(), "content-folder:content");
    assert_eq!(item.change, Some(PartChangeKind::Changed));
    assert_eq!(item.files, ["content/lessons/one.mdx", "content/readme.MD"]);
    // The part that reads it, and on level 1 its App.
    let affected: Vec<&str> = data
        .levels
        .iter()
        .flat_map(|level| &level.boxes)
        .filter(|item| item.mark.as_str() == "may-be-affected")
        .map(|item| item.part.as_str())
        .collect();
    assert!(affected.contains(&"module:a"), "{affected:?}");
}

#[test]
fn a_new_page_that_shows_the_folder_changes_its_card_with_no_changed_file() {
    let before = js(vec![read("content", false)]);
    let mut now = before.clone();
    for part in &mut now.map.parts {
        if part.name.as_str() == "content-folder:content" {
            part.facts.push(Fact {
                name: FactName::ShownAt,
                value: "/learn".to_owned(),
            });
        }
    }
    // The card shows a different text (D139).
    let data = change(&now, &before);
    assert_eq!(data.parts[0].change, Some(PartChangeKind::Changed));
    assert_eq!(data.parts[0].files, [""; 0]);
}
