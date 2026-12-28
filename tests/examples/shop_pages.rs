//! The four pages of `example-shop` that the spec gives byte for byte
//! (09d, 09e): each block `~~~markdown` of those files is compared with
//! the page that the core makes. The path of a block is in the heading
//! above it (`# A data store: data-store/d1-shop-production.md`); the
//! README has none. The time of the pages of `example-fleet` (16b).

use std::path::Path;
use std::time::{Duration, Instant};

use ikarita_core::{map_files, part_summary};
use ikarita_model::Reader;

use super::committed::{VERSION, problems};
use super::harness::map_of;

/// The pages of the spec: (path, bytes), from the blocks of one file.
fn spec_pages(file: &str) -> Vec<(String, String)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/spec")
        .join(file);
    let text = std::fs::read_to_string(&path).expect("the spec file");
    let mut pages = Vec::new();
    let mut heading = String::new();
    let mut block: Option<String> = None;
    for line in text.lines() {
        match &mut block {
            Some(bytes) if line == "~~~" => {
                let page = heading
                    .split_once(": ")
                    .map_or("README.md", |(_, path)| path)
                    .to_owned();
                pages.push((page, std::mem::take(bytes)));
                block = None;
            }
            Some(bytes) => {
                bytes.push_str(line);
                bytes.push('\n');
            }
            None if line == "~~~markdown" => block = Some(String::new()),
            None if line.starts_with("# ") => heading = line.to_owned(),
            None => {}
        }
    }
    pages
}

fn readers() -> Vec<Box<dyn Reader>> {
    ikarita::readers::readers()
}

fn map(name: &str) -> ikarita_core::CoreMap {
    let readers = readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/examples")
        .join(name)
        .join("repo");
    map_of(&repo, &readers).unwrap_or_else(|error| panic!("{name} is mapped: {error}"))
}

#[test]
fn the_four_pages_of_example_shop_are_the_pages_of_the_spec() {
    let shop = map("example-shop");
    let files = map_files(&shop.map, &shop.reach, VERSION);
    let mut pages = spec_pages("09d-committed-map-examples.md");
    pages.extend(spec_pages("09e-committed-map-tests.md"));
    let names: Vec<&str> = pages.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        names,
        [
            "README.md",
            "crate/shop-api.md",
            "crate/shop-api/routes/orders.md",
            "data-store/d1-shop-production.md",
        ]
    );
    for (path, expected) in &pages {
        let made = files
            .iter()
            .find(|file| &file.path == path)
            .unwrap_or_else(|| panic!("no page {path}"));
        let made = String::from_utf8_lossy(&made.bytes);
        assert!(
            made == *expected,
            "{path} is different from the spec:\n{}",
            super::harness::difference(expected, &made)
        );
    }
    // The summary of a data store (09a).
    let d1 = shop
        .map
        .parts
        .iter()
        .find(|part| part.name.as_str() == "d1:shop-production")
        .expect("the D1 database");
    assert_eq!(
        part_summary(d1),
        "D1 database: binding `DB`, database name `shop-production`."
    );
}

/// The pages of `example-fleet` (154 parts) in less than this.
const LIMIT: Duration = Duration::from_secs(2);

#[test]
fn the_pages_of_example_fleet_are_fast() {
    let fleet = map("example-fleet");
    let started = Instant::now();
    let files = map_files(&fleet.map, &fleet.reach, VERSION);
    let took = started.elapsed();
    eprintln!("example-fleet: {} map files took {took:?}", files.len());
    assert!(took < LIMIT, "it took {took:?}");
    // The README, .gitattributes, .gitignore and 154 pages.
    assert_eq!(files.len(), 157);
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples/example-fleet/repo");
    assert_eq!(problems(&fleet.map, &files, &repo), Vec::<String>::new());
}
