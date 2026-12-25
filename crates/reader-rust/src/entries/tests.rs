use std::collections::BTreeSet;

use super::*;

fn a_crate(normal: &[&str]) -> Crate {
    Crate {
        package: "shop".to_owned(),
        manifest: "Cargo.toml".to_owned(),
        folder: String::new(),
        workspace_root: String::new(),
        description: None,
        targets: Vec::new(),
        other_files: Vec::new(),
        normal: normal
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<BTreeSet<_>>(),
        path_dependencies: Vec::new(),
        catalog: Vec::new(),
    }
}

fn texts(crates: &[Crate]) -> Vec<String> {
    fixed_entries(crates)
        .into_iter()
        .map(|entry| entry.text)
        .collect()
}

#[test]
fn no_crate_gives_no_entry() {
    assert!(texts(&[]).is_empty());
}

#[test]
fn a_crate_gives_the_five_entries_and_the_ones_of_each_library_that_it_uses() {
    let made = texts(&[a_crate(&["serde"]), a_crate(&["tauri", "axum"])]);
    assert_eq!(made.len(), 8);
    assert!(made.contains(&"checks that a layer does before an Axum handler".to_owned()));
    // Only the map of Rust code names traits (D859).
    assert!(made.contains(&"calls through a trait".to_owned()));
    assert!(made.contains(&"Rust code inside macro calls".to_owned()));
    assert!(made.contains(&"whether a Tauri command is registered".to_owned()));
    assert!(!made.contains(&"routes of worker::Router".to_owned()));
}
