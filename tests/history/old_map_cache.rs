//! The cache of the map of a commit (13a, "The cache").

use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::Value;

use crate::history::support::{Hist, VERSION, history};

fn cache_file(hist: &Hist, commit: &str) -> std::path::PathBuf {
    hist.tool_folder()
        .join("cache")
        .join(VERSION)
        .join(format!("{commit}.json"))
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("a cache file")).expect("JSON")
}

#[test]
fn the_map_of_a_commit_is_kept_and_read_again() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    let repository = hist.repository();
    let history = history(&hist, &repository);
    let made = history.old_map(&first).expect("the old map");
    let path = cache_file(&hist, &first);
    let mut json = read_json(&path);
    assert_eq!(json["cache"], 5);
    assert_eq!(json["tool"], VERSION);
    assert_eq!(json["commit"], first.as_str());
    let keys: Vec<&String> = json.as_object().expect("an object").keys().collect();
    assert_eq!(
        keys,
        [
            "cache", "commit", "content", "folders", "map", "tool", "unread"
        ]
    );
    // The content of each part, by stable name: the binary first (D366).
    assert_eq!(json["content"][0]["part"], "binary:src/main.rs");
    let content = &json["content"][1];
    assert_eq!(content["part"], "crate:shop-notes");
    assert!(content["files"][0]["sha256"].is_string());
    assert!(content["span"].is_null());
    // A second run reads the file: a label changed in the file shows.
    json["map"]["parts"][0]["label"] = Value::from("from the cache");
    fs::write(&path, json.to_string()).expect("a cache file");
    let old_time = SystemTime::now() - Duration::from_secs(3600);
    File::open(&path)
        .expect("a file")
        .set_modified(old_time)
        .expect("a time");
    let cached = history.old_map(&first).expect("the old map");
    assert_eq!(cached.map.parts[0].label, "from the cache");
    assert_eq!(cached.contents, made.contents);
    // The read set the modification time to the time of the read.
    let modified = fs::metadata(&path)
        .expect("a file")
        .modified()
        .expect("a time");
    assert!(modified > old_time + Duration::from_secs(1800));
    assert_eq!(hist.temporary_folders(), Vec::<String>::new());
}

#[test]
fn an_invalid_cache_file_is_ignored_and_made_again() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    let repository = hist.repository();
    let history = history(&hist, &repository);
    let made = history.old_map(&first).expect("the old map");
    let path = cache_file(&hist, &first);
    let good = read_json(&path);
    let mut cases: Vec<String> = vec!["not JSON".to_owned()];
    for (key, value) in [
        ("cache", Value::from(1)),
        ("tool", Value::from("0.0.1")),
        ("commit", Value::from(format!("{:040x}", 1))),
        ("map", Value::from("no map")),
    ] {
        let mut json = good.clone();
        json[key] = value;
        cases.push(json.to_string());
    }
    // A build from source of the same version with an older format (02c).
    let mut older = good.clone();
    older["map"]["format"] = Value::from(1);
    cases.push(older.to_string());
    for case in cases {
        fs::write(&path, &case).expect("a cache file");
        let again = history.old_map(&first).expect("the old map");
        assert_eq!(again.map, made.map, "{case}");
        assert_eq!(read_json(&path), good, "{case}");
    }
}

#[test]
fn at_most_50_maps_and_the_oldest_go() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    let cache = hist.tool_folder().join("cache");
    let old_version = cache.join("0.0.0-old");
    let this_version = cache.join(VERSION);
    fs::create_dir_all(&old_version).expect("a folder");
    fs::create_dir_all(&this_version).expect("a folder");
    let now = SystemTime::now();
    // 50 files: one in an old version folder (the oldest), 49 here, and
    // 6 files of ages, which do not count.
    let mut paths = Vec::new();
    for number in 0..50 {
        let folder = if number < 1 {
            &old_version
        } else {
            &this_version
        };
        let path = folder.join(format!("{number:040x}.json"));
        fs::write(&path, "{}").expect("a file");
        let time = now - Duration::from_secs(10_000 - number * 10);
        File::open(&path)
            .expect("a file")
            .set_modified(time)
            .expect("a time");
        paths.push(path);
    }
    for number in 0..6 {
        let path = this_version.join(format!("ages-{number:040x}.json"));
        fs::write(&path, "{}").expect("a file");
        File::open(&path)
            .expect("a file")
            .set_modified(now - Duration::from_secs(20_000))
            .expect("a time");
    }
    let repository = hist.repository();
    history(&hist, &repository)
        .old_map(&first)
        .expect("the old map");
    assert!(cache_file(&hist, &first).is_file());
    assert!(!paths[0].exists());
    assert!(paths[1..].iter().all(|path| path.exists()));
    let count = |folder: &Path| {
        fs::read_dir(folder).map_or(0, |entries| {
            entries
                .flatten()
                .filter(|entry| {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    name.ends_with(".json") && !name.starts_with("ages-")
                })
                .count()
        })
    };
    assert_eq!(count(&old_version) + count(&this_version), 50);
    // The old version folder is empty, and deleted.
    assert!(!old_version.exists());
    let ages = fs::read_dir(&this_version)
        .expect("a folder")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("ages-"))
        .count();
    assert_eq!(ages, 6);
}
