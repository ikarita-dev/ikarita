//! The order of `members` in a `[workspace]` and the names of the folders say
//! nothing about the code: they change nothing in the map (04a, 33d, I27).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use ikarita_exec::LanguageRunner;
use ikarita_model::{Facts, Reader, Tree};
use ikarita_reader_rust::RustReader;

/// A new folder outside the repository, removed at the end.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn facts(files: &[(String, String)]) -> Facts {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = format!("ikarita-order-{}-{number}", std::process::id());
    let folder = Folder(std::env::temp_dir().join(name));
    for (path, text) in files {
        let file = folder.0.join(path);
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("a folder");
        std::fs::write(file, text).expect("a file");
    }
    let mut paths: Vec<String> = files.iter().map(|(path, _)| path.clone()).collect();
    paths.sort();
    let tree = Tree {
        root: folder.0.clone(),
        files: paths,
        submodules: Vec::new(),
    };
    let runner = LanguageRunner::with_path(&tree.root, None).expect("a runner");
    RustReader.read(&tree, &runner).expect("the facts")
}

fn orders(names: &[&str]) -> Vec<Vec<String>> {
    if names.is_empty() {
        return vec![Vec::new()];
    }
    let mut all = Vec::new();
    for at in 0..names.len() {
        let mut rest = names.to_vec();
        let first = rest.remove(at);
        for mut own in orders(&rest) {
            own.insert(0, first.to_owned());
            all.push(own);
        }
    }
    all
}

/// The files of an app whose server mounts the router of `settings`, which
/// mounts the one of `keys`. `keys` also has a route that nobody mounts. The
/// folders have the names `server`, `settings` and `keys`.
fn app(members: &[String], [server, settings, keys]: [&str; 3]) -> Vec<(String, String)> {
    let manifest = |name: &str, more: &str| {
        format!(
            "[package]\nname = \"{name}\"\nedition = \"2024\"\n[dependencies]\naxum = \"0.8\"\n{more}"
        )
    };
    let uses = |name: &str, folder: &str| format!("{name} = {{ path = \"../{folder}\" }}\n");
    let file = |path: String, text: &str| (path, text.to_owned());
    vec![
        (
            "Cargo.toml".to_owned(),
            format!("[workspace]\nresolver = \"3\"\nmembers = {members:?}\n"),
        ),
        (
            format!("{server}/Cargo.toml"),
            manifest("server", &uses("settings", settings)),
        ),
        file(
            format!("{server}/src/main.rs"),
            "use axum::Router;\n#[tokio::main]\nasync fn main() {\n    let app = Router::new().nest(\"/api/settings\", settings::router());\n    axum::serve(listener, app).await;\n}\n",
        ),
        (
            format!("{settings}/Cargo.toml"),
            manifest("settings", &uses("keys", keys)),
        ),
        file(
            format!("{settings}/src/lib.rs"),
            "use axum::{Router, routing::get};\npub fn router() -> Router {\n    Router::new().route(\"/all\", get(all)).nest(\"/global\", keys::router())\n}\nasync fn all() {}\n",
        ),
        (format!("{keys}/Cargo.toml"), manifest("keys", "")),
        file(
            format!("{keys}/src/lib.rs"),
            "use axum::{Router, routing::get};\npub fn router() -> Router {\n    Router::new().route(\"/{key}\", get(one))\n}\npub fn alone() -> Router {\n    Router::new().route(\"/alone\", get(one))\n}\nasync fn one() {}\n",
        ),
    ]
}

fn labels(facts: &Facts) -> Vec<&str> {
    let points = facts.parts.iter().flat_map(|part| &part.entry_points);
    let mut labels: Vec<&str> = points.map(|point| point.label.as_str()).collect();
    labels.sort_unstable();
    labels
}

const LABELS: [&str; 3] = [
    "GET /alone",
    "GET /api/settings/all",
    "GET /api/settings/global/{key}",
];

#[test]
fn each_order_of_the_members_gives_the_same_facts() {
    let folders = ["server", "settings", "keys"];
    let first = facts(&app(&folders.map(str::to_owned), folders));
    assert_eq!(labels(&first), LABELS);
    for order in orders(&folders) {
        assert_eq!(facts(&app(&order, folders)), first, "{order:?}");
    }
}

/// The crates are read in the order of their folders: this order must not
/// decide which address a route has.
#[test]
fn the_names_of_the_folders_do_not_change_an_address() {
    for order in orders(&["a", "b", "c"]) {
        let names = [&*order[0], &*order[1], &*order[2]];
        let found = facts(&app(&order, names));
        assert_eq!(labels(&found), LABELS, "{order:?}");
    }
}

/// The files of a folder with a text, from the root.
fn texts(root: &Path) -> Vec<(String, String)> {
    let mut files = Vec::new();
    let mut folders = vec![root.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).expect("a folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
            } else if let Ok(text) = std::fs::read_to_string(&path) {
                let own = path.strip_prefix(root).expect("inside the root");
                files.push((own.to_str().expect("UTF-8").to_owned(), text));
            }
        }
    }
    files
}

#[test]
fn the_examples_give_the_same_facts_with_the_members_in_the_other_order() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let mut count = 0;
    for example in std::fs::read_dir(examples).expect("the examples") {
        let root = example.expect("an example").path().join("repo");
        let Ok(manifest) = std::fs::read_to_string(root.join("Cargo.toml")) else {
            continue;
        };
        let list = manifest.split_once("members = [").map(|(_, rest)| rest);
        let Some((list, _)) = list.and_then(|rest| rest.split_once(']')) else {
            continue;
        };
        let mut names: Vec<&str> = list.split(',').map(str::trim).collect();
        names.retain(|name| !name.is_empty());
        if names.len() < 2 {
            continue;
        }
        names.reverse();
        // One line for one line: the places in the file stay.
        let other = manifest.replacen(list, &names.join(", "), 1);
        if other.lines().count() != manifest.lines().count() {
            continue;
        }
        let files = texts(&root);
        let mut turned = files.clone();
        for (path, text) in &mut turned {
            if path == "Cargo.toml" {
                text.clone_from(&other);
            }
        }
        assert_eq!(facts(&turned), facts(&files), "{}", root.display());
        count += 1;
    }
    assert!(count >= 5, "only {count} examples have two members");
}
