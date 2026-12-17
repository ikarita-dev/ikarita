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
    let text = manifest_description("Text.", "crates/a/Cargo.toml", "Cargo.toml", &read);
    Some((text.place.path, text.place.line, text.last_line))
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
fn no_key_gives_the_whole_file_as_the_place() {
    assert_eq!(
        place("[package]\nname = \"a\"\n", ""),
        Some(("crates/a/Cargo.toml".to_owned(), None, 1))
    );
    let dotted = "[package]\nname = \"a\"\ndescription.workspace = true\n";
    assert_eq!(
        place(dotted, "[workspace]\n"),
        Some(("crates/a/Cargo.toml".to_owned(), None, 1))
    );
}

#[test]
fn an_inline_package_table_keeps_its_description() {
    let manifest = "package = { name = \"a\", description = \"Text.\" }\n";
    assert_eq!(
        place(manifest, ""),
        Some(("crates/a/Cargo.toml".to_owned(), Some(1), 1))
    );
}

#[test]
fn a_workspace_table_is_found() {
    assert!(has_workspace_table(
        "[package]\nname = \"a\"\n[workspace]\n"
    ));
    assert!(has_workspace_table(
        "[workspace.package]\nversion = \"1\"\n"
    ));
    assert!(!has_workspace_table("[package]\nname = \"a\"\n"));
}
