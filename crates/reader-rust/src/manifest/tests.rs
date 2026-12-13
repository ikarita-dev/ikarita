use super::*;

fn files(manifest: &'static str, root: &'static str) -> impl Fn(&str) -> Option<String> {
    move |path: &str| match path {
        "crates/a/Cargo.toml" => Some(manifest.to_owned()),
        "Cargo.toml" => Some(root.to_owned()),
        _ => None,
    }
}

fn place(manifest: &'static str, root: &'static str) -> Option<(String, Option<u32>, u32)> {
    let read = files(manifest, root);
    cargo_description("Text.", "crates/a/Cargo.toml", "Cargo.toml", &read)
        .map(|text| (text.place.path, text.place.line, text.last_line))
}

#[test]
fn a_description_on_one_line() {
    let manifest = "[package]\nname = \"a\"\n\ndescription = \"Text.\"\n";
    assert_eq!(
        place(manifest, ""),
        Some(("crates/a/Cargo.toml".to_owned(), Some(4), 4))
    );
}

#[test]
fn a_description_on_several_lines() {
    let manifest = "[package]\nname = \"a\"\ndescription = \"\"\"\nText.\nMore.\n\"\"\"\nversion = \"1.0.0\"\n";
    assert_eq!(
        place(manifest, ""),
        Some(("crates/a/Cargo.toml".to_owned(), Some(3), 6))
    );
}

#[test]
fn a_description_of_the_workspace() {
    let root = "[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.package]\nversion = \"1.0.0\"\ndescription = \"Text.\"\n";
    let dotted = "[package]\nname = \"a\"\ndescription.workspace = true\n";
    assert_eq!(
        place(dotted, root),
        Some(("Cargo.toml".to_owned(), Some(6), 6))
    );
    let inline = "[package]\nname = \"a\"\ndescription = { workspace = true }\n";
    assert_eq!(
        place(inline, root),
        Some(("Cargo.toml".to_owned(), Some(6), 6))
    );
}

#[test]
fn no_key_gives_no_place() {
    assert_eq!(place("[package]\nname = \"a\"\n", ""), None);
}
