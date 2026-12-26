//! The tests of the moves of the entries (29a, "Moves and removals").

use ikarita_model::{Map, Unread};

use super::super::tests::{entry, map};
use super::super::{DescriptionFile, EntryFiles, Gone, Head, Homes, Moved, Now, settle};

/// A tree with each file read.
pub fn tree_of(map: &Map) -> Now<'_> {
    Now {
        map,
        unread: &[],
        files: &[],
    }
}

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
        unread: false,
    };
    let mut all = made(&["module:shop-api::auth", "module:shop-api::state"]);
    let moved = {
        let head = head(&[(auth, login)]);
        settle(&mut all, tree_of(&now), Gone::Remove, || Some(&head))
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
        settle(&mut all, tree_of(&now), Gone::Remove, || Some(&head))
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
        settle(&mut all, tree_of(&now), Gone::Remove, || Some(&head)).is_empty()
    });
    assert_eq!(all, kept);
    let mut all = made(&["module:shop-api::auth"]);
    assert!(settle(&mut all, tree_of(&now), Gone::Remove, || None).is_empty());
    assert_eq!(all.orphans(&now).len(), 1);
}

/// A map with no module `auth`, and the same code under another name.
fn unread_maps() -> (Map, Map) {
    let old = map("example-shop");
    let auth = "crates/shop-api/src/auth.rs";
    let other = renamed(
        &old,
        "module:shop-api::auth",
        "module:shop-api::login",
        auth,
    );
    (old, other)
}

fn settled(now: Now, head: Head) -> (Vec<Moved>, Vec<String>) {
    let homes = Homes::of(&head.map);
    let mut all = EntryFiles::default();
    all.set("module:shop-api::auth", entry("Text."), &homes);
    let moved = settle(&mut all, now, Gone::Remove, || Some(&head));
    let names = all.names().into_iter().map(str::to_owned).collect();
    (moved, names)
}

#[test]
fn an_unread_part_keeps_its_text_and_gives_it_to_no_other_part() {
    let (old, now) = unread_maps();
    let head = |unread| Head {
        map: old.clone(),
        renames: Vec::new(),
        unread,
    };
    let files = ["crates/shop-api/src/auth.rs".to_owned()];
    let tree = |unread| Now {
        map: &now,
        unread,
        files: &files,
    };
    // Each file is read: the new name at the same path takes the text.
    let (moved, names) = settled(tree(&[]), head(false));
    assert_eq!(moved.len(), 1);
    assert_eq!(names, ["module:shop-api::login"]);
    // A manifest cannot be read, now or at `HEAD`: the text stays.
    let unread = [Unread::file("Cargo.toml")];
    for (now, head) in [(tree(&unread), head(false)), (tree(&[]), head(true))] {
        let (moved, names) = settled(now, head);
        assert_eq!(moved, []);
        assert_eq!(names, ["module:shop-api::auth"]);
    }
}

#[test]
fn a_rename_of_git_moves_the_text_also_while_a_manifest_is_unread() {
    let old = map("example-shop");
    let login = "crates/shop-api/src/login.rs";
    let now = renamed(
        &old,
        "module:shop-api::auth",
        "module:shop-api::login",
        login,
    );
    let head = Head {
        map: old,
        renames: vec![("crates/shop-api/src/auth.rs".to_owned(), login.to_owned())],
        unread: false,
    };
    let unread = [Unread::file("web/package.json")];
    let files = [login.to_owned()];
    let now = Now {
        map: &now,
        unread: &unread,
        files: &files,
    };
    assert_eq!(settled(now, head).1, ["module:shop-api::login"]);
}

#[test]
fn a_code_file_counts_only_when_head_could_read_it() {
    let old = map("example-shop");
    let mut now = old.clone();
    now.parts
        .retain(|part| part.name.as_str() != "module:shop-api::auth");
    let entry = ikarita_model::NotLookedFor {
        text: "files with a syntax error".to_owned(),
        place: Some(ikarita_model::Place::file("src/broken.rs")),
    };
    now.not_looked_for.push(entry.clone());
    let head = |map: Map| Head {
        map,
        renames: Vec::new(),
        unread: false,
    };
    let (moved, names) = settled(tree_of(&now), head(old.clone()));
    assert_eq!((moved.len(), names.len()), (0, 1));
    // `HEAD` has the same file with the same error: the part is gone.
    let mut before = old;
    before.not_looked_for.push(entry);
    let (moved, names) = settled(tree_of(&now), head(before));
    assert_eq!((moved.len(), names.len()), (1, 0));
}
