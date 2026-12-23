//! The tests of the description files (29c, "The tests"): the written form and its fixed point, the errors with their line, the place of an entry, and the moves.

use std::collections::BTreeMap;

use ikarita_core::Entry;
use ikarita_model::Map;

use super::{DescriptionFile, EntryFiles, FileEntry, Head, Homes, Moved, NotFound, find, settle};

const FILE: &str = r#"# The descriptions of the parts of shop-api. Write them with: ikarita describe

["crate:shop-api"]
text = "The REST API of the \"shop\": C:\\orders."
by = "human:Ada"
at = 2026-12-02T09:15:00+09:00
code = "sha256:91c0d2e4b7aa1f03"

["module:shop-api::refunds"]
text = """
Refunds an order: checks the payment state,
and says ""\"done""\" to the C:\\ shop\""""
by = "tool/model"
at = 2026-12-23T02:40:00Z
code = "sha256:3f9a07c21be8d644"
a-new-key = 3
mood = { good = true }
"#;

fn parse(text: &str) -> DescriptionFile {
    DescriptionFile::parse("d.toml", text.as_bytes())
        .expect("a good file")
        .0
}

#[test]
fn the_written_form_is_a_fixed_point() {
    let (file, notes) = DescriptionFile::parse("d.toml", FILE.as_bytes()).expect("a file");
    assert_eq!(file.title, "shop-api");
    assert_eq!(
        file.entries["crate:shop-api"].entry.text,
        "The REST API of the \"shop\": C:\\orders."
    );
    assert_eq!(
        file.entries["module:shop-api::refunds"].entry.text,
        "Refunds an order: checks the payment state,\nand says \"\"\"done\"\"\" to the C:\\ shop\""
    );
    let lines: Vec<&str> = notes.iter().map(|note| note.message.as_str()).collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("d.toml:16: "), "{lines:?}");
    assert_eq!(file.text(), FILE);
}

/// Each doc comment of the examples, and texts that look like TOML or
/// HTML, come back as they were.
#[test]
fn each_text_comes_back() {
    let mut texts: Vec<String> = [
        "A \"\"\" in\na text.",
        "\"\"\"\n\"\"\"\"\"",
        "Ends with \\\nand \\",
        "[table]\nkey = 'x' # no comment",
        "['a']",
        "<script>alert(1)</script>",
        "Tab\there.",
        "Un œuf 🥚\u{202e}.",
        "\\u0041 stays.",
        "A line\n\n\nand one more",
    ]
    .map(str::to_owned)
    .to_vec();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    for folder in std::fs::read_dir(root).expect("the examples").flatten() {
        let Ok(json) = std::fs::read_to_string(folder.path().join("expected/map.json")) else {
            continue;
        };
        let value: serde_json::Value = serde_json::from_str(&json).expect("JSON");
        for part in value["parts"].as_array().into_iter().flatten() {
            if let Some(text) = part["description"]["docComment"]["text"].as_str() {
                texts.push(text.to_owned());
            }
        }
    }
    assert!(texts.len() > 100, "{}", texts.len());
    let mut file = DescriptionFile {
        title: "x".to_owned(),
        ..DescriptionFile::default()
    };
    for (at, text) in texts.iter().enumerate() {
        let Ok(text) = ikarita_core::entry_text(text) else {
            continue;
        };
        let entry = Entry {
            text,
            ..Entry::default()
        };
        // A stable name can hold each character of a path.
        file.entries.insert(
            format!("js-file:{at}/a \"b\" \\ é\u{7}.ts"),
            FileEntry {
                entry,
                unknown: BTreeMap::new(),
            },
        );
    }
    let written = file.text();
    let read = parse(&written);
    assert_eq!(read, file);
    assert_eq!(read.text(), written);
}

#[test]
fn a_file_of_a_person_gets_the_written_form_at_the_first_write() {
    let text = "# The descriptions of the parts of x\n# mine\n['b']\ncode='c'\ntext='''\nB.  \n'''\n[a]\r\ntext = \"A.\"\r\n";
    let written = parse(text).text();
    assert_eq!(
        written,
        "# The descriptions of the parts of x. Write them with: ikarita describe\n\n[\"a\"]\ntext = \"A.\"\n\n[\"b\"]\ntext = \"B.\"\ncode = \"c\"\n"
    );
    assert_eq!(parse(&written).text(), written);
}

#[test]
fn a_bad_file_names_its_line() {
    let bad = |text: &str| {
        let error = DescriptionFile::parse("d.toml", text.as_bytes()).expect_err(text);
        assert_eq!(error.code, "descriptions-bad");
        error.reason
    };
    for (text, reason) in [
        ("a = ", "d.toml:1: the file is not TOML"),
        ("\n\n[a]\nby = \"x\"\n", "d.toml:3: the entry a has no text"),
        ("[a]\ntext = 3\n", "d.toml:2: text must be a text"),
        (
            "[a]\ntext = \"  \"\n",
            "d.toml:2: text: Write at least one sentence",
        ),
        (
            "[a]\ntext = \"A \\u0007 bell.\"\n",
            "d.toml:2: text: Remove the control characters",
        ),
        ("a = 3\n", "d.toml:1: a must be a table"),
        (
            "[a]\ntext = \"A.\"\n<<<<<<< ours\n",
            "d.toml:3: the file has a merge conflict",
        ),
        (
            "[a]\ntext = \"A.\"\nby = \"a\\nb\"\n",
            "d.toml:3: by must be one line with no control characters",
        ),
    ] {
        assert_eq!(bad(text), reason);
    }
    assert!(bad("[a]\ntext = \"A.\"\nat = 2026-12-02\n").starts_with("d.toml:3: at must be"));
    assert!(bad("[a]\ntext = \"A.\"\n[a]\ntext = \"B.\"\n").starts_with("d.toml:"));
}

fn map(example: &str) -> Map {
    let path = format!(
        "{}/testdata/examples/{example}/expected/map.json",
        env!("CARGO_MANIFEST_DIR")
    );
    Map::from_json(&std::fs::read_to_string(path).expect("a map")).expect("a map")
}

fn entry(text: &str) -> FileEntry {
    FileEntry {
        entry: Entry {
            text: text.to_owned(),
            ..Entry::default()
        },
        unknown: BTreeMap::new(),
    }
}

#[test]
fn an_entry_has_its_home_and_a_file_with_no_entry_goes() {
    let map = map("example-shop");
    let homes = Homes::of(&map);
    let mut all = EntryFiles::default();
    all.set("module:shop-api::auth", entry("Auth."), &homes);
    all.set("d1:shop-production", entry("Data."), &homes);
    all.set("module:no", entry("No."), &homes);
    let files: Vec<(&str, &str)> = all
        .files
        .iter()
        .map(|(path, file)| (path.as_str(), file.title.as_str()))
        .collect();
    assert_eq!(
        files,
        [
            ("docs/ikarita/descriptions/crate/shop-api.toml", "shop-api"),
            (
                "docs/ikarita/descriptions/top.toml",
                "this repository with no App"
            ),
        ]
    );
    all.remove("d1:shop-production");
    assert_eq!(all.files.len(), 1);
    // An entry in the file of another App goes home.
    let mut other = EntryFiles::default();
    let mut file = DescriptionFile::default();
    file.entries
        .insert("module:shop-api::auth".to_owned(), entry("Auth."));
    other.files.insert(
        "docs/ikarita/descriptions/crate/shop-cli.toml".to_owned(),
        file,
    );
    assert!(settle(&mut other, &map, || None).is_empty());
    assert_eq!(other, all);
}

#[test]
fn a_part_is_named_by_its_path_or_its_name() {
    let map = map("example-shop");
    let name = |text: &str| find(&map, text).map(|part| part.name.as_str().to_owned());
    let auth = Ok("module:shop-api::auth".to_owned());
    assert_eq!(name("module:shop-api::auth"), auth);
    assert_eq!(name("crates/shop-api/src/auth.rs"), auth);
    assert_eq!(name("./crates/shop-api/src/auth.rs"), auth);
    let app = Ok("crate:shop-core".to_owned());
    assert_eq!(name("crates/shop-core/"), app);
    assert_eq!(name("crates/shop-core/src/lib.rs"), app);
    assert_eq!(name("crates/none.rs"), Err(NotFound::Unknown));
    assert_eq!(name("wrangler.toml"), Err(NotFound::Unknown));
    // The root Go package of a module is in the folder of the module.
    assert_eq!(
        name("tools/sync"),
        Err(NotFound::Ambiguous(vec![
            "go-module:tools/sync".to_owned(),
            "go-package:tools/sync".to_owned()
        ]))
    );
}

/// A folder with no index file has its first file as its code: the path
/// names the file, and the path of the folder the folder.
#[test]
fn the_path_of_a_file_is_not_the_path_of_its_folder() {
    for example in [
        "js-imports",
        "js-folders",
        "content-next",
        "ruby-rails-routes",
    ] {
        let map = map(example);
        for part in map.parts.iter().filter(|part| part.name.key_is_path()) {
            if part.role.is_code() {
                let found = find(&map, part.name.key()).map(|found| &found.name);
                assert_eq!(found, Ok(&part.name), "{example}");
            }
        }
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
    };
    let mut all = made(&["module:shop-api::auth", "module:shop-api::state"]);
    let moved = settle(&mut all, &now, || Some(head(&[(auth, login)])));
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
    let moved = settle(&mut all, &now, || Some(head(&[])));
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
    assert!(settle(&mut all, &now, || Some(head(&[]))).is_empty());
    assert_eq!(all, kept);
    let mut all = made(&["module:shop-api::auth"]);
    assert!(settle(&mut all, &now, || None).is_empty());
    assert_eq!(all.orphans(&now).len(), 1);
}
