//! The proof of the five roles (D204): the core and the pages draw the map
//! of a language that they do not know. With `IKARITA_ROLES_PAGE=<file>`
//! the test also writes the interactive page there, with one part of each
//! role, and the browser tests open it (12g).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use ikarita::history::Compared;
use ikarita::snapshot::{CodeLinks, Header, Mode, Views, snapshot_json};
use ikarita_core::{Band, CoreMap, DiskFiles, PartTree, levels, map_files, map_tree};
use ikarita_model::{
    CommandRunner, Folder, Map, Program, Role, RunError, RunOutput, StableName, Tree,
};

use super::later_reader::{FILES, LaterReader};

/// A runner that runs nothing.
struct NoCommands;

impl CommandRunner for NoCommands {
    fn run(&self, _: Program, _: &[&str], _: &Folder) -> Result<RunOutput, RunError> {
        Err(RunError::Internal {
            message: "this reader runs no command".to_owned(),
        })
    }
}

/// The map of the example; `test` names its temporary folder.
fn made(test: &str) -> CoreMap {
    let root: PathBuf =
        std::env::temp_dir().join(format!("later-language-{}-{test}", std::process::id()));
    for (path, text) in FILES {
        let file = root.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("the folder");
        fs::write(file, text).expect("the file");
    }
    let mut files: Vec<String> = FILES.iter().map(|(path, _)| (*path).to_owned()).collect();
    files.sort();
    let tree = Tree {
        root: root.clone(),
        files,
        submodules: Vec::new(),
    };
    let made = map_tree(
        &tree,
        &[&LaterReader],
        &NoCommands,
        Some(&DiskFiles::new(tree.root.clone())),
    )
    .expect("a map");
    let _ = fs::remove_dir_all(root);
    made
}

#[test]
fn the_core_makes_a_map_of_the_five_roles() {
    let made = made("map");
    let roles: BTreeMap<&str, Role> = made
        .map
        .parts
        .iter()
        .map(|part| (part.name.as_str(), part.role))
        .collect();
    assert_eq!(
        roles.into_iter().collect::<Vec<_>>(),
        [
            ("gem-service:stripe", Role::Outside),
            ("postgres:shop", Role::Data),
            ("ruby-app:shop", Role::App),
            ("ruby-class:shop/app/models/cart.rb", Role::Inside),
            ("ruby-class:shop/app/models/order.rb", Role::Inside),
            ("ruby-cron:shop/nightly", Role::Job),
            ("ruby-folder:shop/app/models", Role::Inside),
        ]
    );
    assert_eq!(Map::from_json(&made.map.to_json()).as_ref(), Ok(&made.map));
    // The data and the outside service are in the last rows; the job is
    // in the first rows of the frame (21d).
    let first = &levels(&made.map, None)[0];
    let band = |band: Band| -> Vec<&str> {
        first
            .boxes
            .iter()
            .filter(|item| item.band == band)
            .map(|item| item.part.as_str())
            .collect()
    };
    assert_eq!(band(Band::Store), ["gem-service:stripe", "postgres:shop"]);
    assert_eq!(band(Band::Job), ["ruby-cron:shop/nightly"]);
}

#[test]
fn the_committed_pages_show_the_word_the_role_and_the_shape() {
    let made = made("pages");
    let files: BTreeMap<String, String> = map_files(&made.map, &made.reach, "0.0.0")
        .into_iter()
        .map(|file| (file.path, String::from_utf8(file.bytes).expect("UTF-8")))
        .collect();
    let names: Vec<&str> = files.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            ".gitattributes",
            ".gitignore",
            "README.md",
            "data-store/postgres-@shop.md",
            "job/ruby-cron-@shop-nightly.md",
            "outside-service/gem-service-stripe.md",
            "ruby-app/shop.md",
            "ruby-app/shop/models.md",
            "ruby-app/shop/models/+c+art.md",
            "ruby-app/shop/models/+o+rder.md",
        ]
    );
    let readme = &files["README.md"];
    for shape in [
        "(\"Rails app shop\")",
        "[(\"PostgreSQL database shop\")]",
        "[/\"payment API stripe\"/]",
        ">\"scheduled task shop/nightly\"]",
        "The data stores and the outside services are in the last rows. The jobs are in the first rows.",
    ] {
        assert!(readme.contains(shape), "{shape}\n{readme}");
    }
    let service = &files["outside-service/gem-service-stripe.md"];
    assert!(
        service.contains("- Kind: payment API\n- Role: outside service\n"),
        "{service}"
    );
    let job = &files["job/ruby-cron-@shop-nightly.md"];
    assert!(
        job.contains("- Kind: scheduled task\n- Role: job\n"),
        "{job}"
    );
    assert!(files["ruby-app/shop/models/+o+rder.md"].contains("import"));
}

/// The interactive page of the example, with the compared map of the same
/// example without its job, so that the change view has a new job.
#[test]
fn the_interactive_page_has_a_part_of_each_role() {
    let now = made("page");
    let mut before = now.clone();
    let job = StableName::from_text("ruby-cron:shop/nightly");
    before.map.parts.retain(|part| part.name != job);
    before
        .map
        .relations
        .retain(|relation| relation.from != job && relation.to != job);
    before.contents.retain(|content| content.part != job);
    let views = Views::of(&now, Some(&before), &[]);
    let header = Header {
        made: 0,
        mode: Mode::File,
        repository: "later-language",
        commit: None,
        uncommitted: false,
        start: String::new(),
        compared: Compared {
            case: "since",
            commit: Some("0".repeat(40)),
            time: None,
            since: Some("HEAD~1".to_owned()),
            message: None,
        },
        ages: &[],
        code_links: CodeLinks::default(),
        description_files: None,
        served: false,
    };
    let snapshot = snapshot_json(&header, &now, &views, &PartTree::default(), &[]);
    for role in Role::ALL {
        assert!(snapshot.contains(&format!("\"role\":\"{role}\"")), "{role}");
    }
    assert!(!snapshot.contains("\"kind\""), "the page gets no kind");
    let page = ikarita_view::local_page("0.0.0", &snapshot, None, None);
    if let Some(file) = std::env::var_os("IKARITA_ROLES_PAGE") {
        fs::write(file, page).expect("the page");
    }
}
