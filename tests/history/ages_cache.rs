//! The cache of the ages for one `HEAD` (13b, "Keeping open fast").

use std::fs::{self, File};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use ikarita::history::AgeState;

use crate::history::ages::{age_of, ages};
use crate::history::support::{Hist, VERSION};

fn ages_file(hist: &Hist) -> std::path::PathBuf {
    hist.tool_folder()
        .join("cache")
        .join(VERSION)
        .join(format!("ages-{}.json", hist.rev("HEAD")))
}

#[test]
fn the_ages_of_head_are_kept_and_read_again() {
    let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
    let head = hist.rev("HEAD");
    hist.repo.write("src/fresh.rs", "//! New.\n");
    let lib = hist.repo.read("src/lib.rs");
    hist.repo.write("src/lib.rs", &format!("{lib}mod fresh;\n"));
    let first = ages(&hist);
    let path = ages_file(&hist);
    let mut json: Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("the file")).expect("JSON");
    assert_eq!(json["cache"], 1);
    assert_eq!(json["tool"], VERSION);
    assert_eq!(json["head"], head.as_str());
    let entries = json["ages"].as_array().expect("a list").clone();
    // Only the committed ages, one entry for each key: `cycle` and
    // `cycle::back` have the same range and the same file. Sorted by
    // their ranges.
    let committed = first
        .iter()
        .filter(|age| age.state == AgeState::Committed)
        .count();
    assert_eq!(entries.len(), committed - 1);
    let keys: Vec<String> = entries
        .iter()
        .map(|entry| {
            let range = &entry["ranges"][0];
            format!(
                "{}:{:05}",
                range["path"].as_str().expect("a path"),
                range["first"]
            )
        })
        .collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);
    let lines = entries
        .iter()
        .find(|entry| entry["ranges"][0]["path"] == "src/billing/lines.rs")
        .expect("an entry");
    assert_eq!(lines["files"], serde_json::json!(["src/billing/lines.rs"]));
    assert!(lines["span"].is_null());
    assert_eq!(lines["commit"], head.as_str());
    assert_eq!(lines["oldest"], false);
    // A second run uses the entry: a count changed in the file shows.
    for entry in json["ages"].as_array_mut().expect("a list") {
        entry["after"] = Value::from(42);
    }
    fs::write(&path, json.to_string()).expect("the file");
    let second = ages(&hist);
    let billing = age_of(&second, "module:shop-files::billing::lines");
    assert_eq!(billing.after, Some(42));
    assert_eq!(
        age_of(&second, "module:shop-files::fresh").state,
        AgeState::NotCommitted
    );
    // An invalid file is ignored and made again.
    fs::write(&path, "{\"cache\": 1}").expect("the file");
    let third = ages(&hist);
    assert_eq!(third, first);
    assert!(
        fs::read_to_string(&path)
            .expect("the file")
            .contains("\"head\"")
    );
}

#[test]
fn at_most_five_files_of_ages() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let folder = hist.tool_folder().join("cache").join(VERSION);
    fs::create_dir_all(&folder).expect("a folder");
    let now = SystemTime::now();
    let mut paths = Vec::new();
    for number in 0..5u64 {
        let path = folder.join(format!("ages-{number:040x}.json"));
        fs::write(&path, "{}").expect("a file");
        File::open(&path)
            .expect("a file")
            .set_modified(now - Duration::from_secs(1000 - number))
            .expect("a time");
        paths.push(path);
    }
    ages(&hist);
    assert!(ages_file(&hist).is_file());
    assert!(!paths[0].exists());
    assert!(paths[1..].iter().all(|path| path.exists()));
}
