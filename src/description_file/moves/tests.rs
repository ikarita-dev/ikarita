//! The tests of the moves of the entries (29a, "Moves and removals").

use ikarita_model::Map;

use super::super::tests::{entry, map};
use super::super::{DescriptionFile, EntryFiles, Gone, Head, Homes, Moved, settle};

/// The map with a new name and a new path for a module.
fn renamed(map: &Map, from: &str, to: &str, path: &str) -> Map {
    let json = map
        .to_json()
        .replace(&format!("\"{from}\""), &format!("\"{to}\""));
    let mut new = Map::from_json(&json).unwrap_or_else(|_| {
        let mut new = map.clone();
        for part in &mut new.parts {
            if part.name.as_str() == from {
                part.name = ikarita_model::StableName::from_text(to);
            }
        }
        new.sort();
        new
    });
    for part in &mut new.parts {
        if part.name.as_str() == to {
            part.code.path = path.to_owned();
            part.files = vec![path.to_owned()];
        }
    }
    new
}

#[test]
fn an_entry_follows_a_rename_and_goes_with_a_removed_part() {
    let old = map("example-shop");
    let homes = Homes::of(&old);
    let auth = "crates/shop-api/src/auth.rs";
    let made = |names: &[&str]| {
        let mut all = EntryFiles::default();
        for name in names {
            all.set(name, entry("Text."), &homes);
        }
        all
    };
    let login = "crates/shop-api/src/login.rs";
    let now = renamed(
        &old,
        "module:shop-api::auth",
        "module:shop-api::login",
        login,
    );
    let head = |renames: &[(&str, &str)]| Head {
        map: old.clone(),
        renames: renames
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect(),
    };
    let mut all = made(&["module:shop-api::auth", "module:shop-api::state"]);
    let moved = {
        let head = head(&[(auth, login)]);
        settle(&mut all, &now, Gone::Remove, || Some(&head))
    };
    assert_eq!(
        moved,
        [Moved::To {
            from: "module:shop-api::auth".to_owned(),
            to: "module:shop-api::login".to_owned()
        }]
    );
    assert_eq!(
        all.names().into_iter().collect::<Vec<_>>(),
        ["module:shop-api::login", "module:shop-api::state"]
    );
    // No rename explains it: the part is gone.
    let mut all = made(&["module:shop-api::auth"]);
    let moved = {
        let head = head(&[]);
        settle(&mut all, &now, Gone::Remove, || Some(&head))
    };
    assert_eq!(
        moved,
        [Moved::Removed {
            from: "module:shop-api::auth".to_owned()
        }]
    );
    assert!(all.files.is_empty());
    // A name that `HEAD` never had stays, and so does each entry when the
    // map of `HEAD` is not known.
    let mut file = DescriptionFile::default();
    file.entries
        .insert("module:typed::wrong".to_owned(), entry("T."));
    let mut all = EntryFiles::default();
    all.files
        .insert("docs/ikarita/descriptions/top.toml".to_owned(), file);
    let kept = all.clone();
    assert!({
        let head = head(&[]);
        settle(&mut all, &now, Gone::Remove, || Some(&head)).is_empty()
    });
    assert_eq!(all, kept);
    let mut all = made(&["module:shop-api::auth"]);
    assert!(settle(&mut all, &now, Gone::Remove, || None).is_empty());
    assert_eq!(all.orphans(&now).len(), 1);
}
