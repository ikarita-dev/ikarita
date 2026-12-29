//! The way of each address of the Next.js example (35c, "The tests"), compared with `expected/way.txt`. A person or an agent writes this file by hand from the code: no update writes it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use ikarita_core::{CoreMap, WayUse};
use ikarita_model::{Interface, StableName};
use ikarita_reader_js::JsReader;

use super::harness::{difference, map_of};
use super::request::{is_comment, sign};

/// The name of each number: the API addresses, the pages, then the pieces.
fn names(made: &CoreMap) -> BTreeMap<u32, String> {
    let parts = made.map.parts.iter();
    let rest = parts.clone().flat_map(|part| {
        let own = part.entry_points.iter();
        let own = own.filter(|own| own.interface == Interface::Rest);
        own.map(|own| own.label.clone())
    });
    let pages = parts.flat_map(|part| part.pages.iter().map(|own| own.label.clone()));
    let mut names: BTreeMap<u32, String> = (0..).zip(rest.chain(pages)).collect();
    for file in made.reach.ways.values() {
        for ((_, name), own) in &file.functions {
            for number in &own.answers {
                names.entry(*number).or_insert_with(|| name.clone());
            }
        }
    }
    names
}

fn way_text(made: &CoreMap) -> String {
    let names = names(made);
    let label = |name: &StableName| {
        let own = made.map.parts.iter().find(|part| part.name == *name);
        own.map_or_else(String::new, |own| own.label.clone())
    };
    let mut all: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for name in names.values() {
        all.insert(name, BTreeSet::new());
    }
    let functions = made.reach.ways.values().flat_map(|own| &own.functions);
    for ((_, what), own) in functions.flat_map(|(_, own)| &own.uses) {
        let text = match what {
            WayUse::Reads(name) => format!("reads {name}"),
            WayUse::Writes(name) => format!("writes {name}"),
            WayUse::Open => "open".to_owned(),
            WayUse::Calls(name) => format!("calls {}", label(name)),
            WayUse::Shows(name) => format!("shows {name}"),
            WayUse::Asks(number) => format!("asks {}", names[number]),
            WayUse::Gap(_, text) => format!("gap {text}"),
            WayUse::Through(..) => continue,
        };
        for (list, sure) in [(&own.sure, true), (&own.approximate, false)] {
            for number in list {
                let lines = all.entry(&names[number]).or_default();
                lines.insert(format!("{}{text}", sign(sure)));
            }
        }
    }
    let mut text = String::new();
    for (name, lines) in all {
        text.push_str(name);
        text.push('\n');
        for line in lines {
            text.push_str(&format!("  {line}\n"));
        }
        text.push('\n');
    }
    format!("{}\n", text.trim())
}

#[test]
fn each_address_of_the_next_examples_has_the_way_that_a_person_found_in_the_code() {
    compare("js-next-workshop");
    compare("js-next-prisma");
}

fn compare(example: &str) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let example = folder.join(example);
    let made = map_of(&example.join("repo"), &[&JsReader]).expect("the map");
    let expected = fs::read_to_string(example.join("expected/way.txt")).expect("the file");
    let expected: Vec<&str> = expected.lines().filter(|line| !is_comment(line)).collect();
    let expected = format!("{}\n", expected.join("\n").trim());
    let found = way_text(&made);
    assert!(found == expected, "{}", difference(&expected, &found));
}
