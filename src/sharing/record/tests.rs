use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use super::{Entry, RecordError, read, update};
use crate::history::time::{parse_utc_time, utc_time};

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("record-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    folder.join("data").join("tool").join("shares.json")
}

fn entry(id: char, created: &str, expires: &str) -> Entry {
    Entry {
        id: id.to_string().repeat(22),
        service: "https://share.example".to_owned(),
        delete_token: "A".repeat(43),
        created: created.to_owned(),
        expires: expires.to_owned(),
        repository: "example-shop".to_owned(),
        commit: None,
    }
}

const NOW: &str = "2026-12-16T00:00:00Z";

fn now() -> i64 {
    parse_utc_time(NOW).expect("a time")
}

#[test]
fn a_write_makes_the_folder_700_and_the_file_600() {
    let path = folder("modes");
    update(&path, now(), |shares| {
        shares.push(entry('a', NOW, "2027-01-01T00:00:00Z"));
    })
    .expect("a write");
    let mode =
        |path: &std::path::Path| fs::metadata(path).expect("there").permissions().mode() & 0o777;
    assert_eq!(mode(path.parent().expect("a folder")), 0o700);
    assert_eq!(mode(&path), 0o600);
    // The modes are set again at each write.
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).expect("a mode");
    update(&path, now(), |_| {}).expect("a write");
    assert_eq!(mode(&path), 0o600);
    assert_eq!(read(&path).expect("a record").len(), 1);
    let _ = fs::remove_dir_all(path.ancestors().nth(3).expect("the test folder"));
}

#[test]
fn a_write_removes_the_stopped_shares_and_sorts_the_newest_first() {
    let path = folder("order");
    update(&path, now(), |shares| {
        shares.push(entry('a', "2026-12-01T00:00:00Z", "2027-01-01T00:00:00Z"));
        shares.push(entry('b', "2026-12-10T00:00:00Z", "2027-01-01T00:00:00Z"));
        shares.push(entry('c', "2026-11-01T00:00:00Z", NOW));
    })
    .expect("a write");
    let ids: Vec<char> = read(&path)
        .expect("a record")
        .iter()
        .map(|entry| entry.id.chars().next().expect("a letter"))
        .collect();
    assert_eq!(ids, ['b', 'a']);
    let text = fs::read_to_string(&path).expect("the file");
    assert!(
        text.starts_with("{\n  \"format\": 1,\n  \"shares\": [\n"),
        "{text}"
    );
    assert!(text.contains("\"deleteToken\""));
    assert!(text.ends_with("}\n"));
    let _ = fs::remove_dir_all(path.ancestors().nth(3).expect("the test folder"));
}

#[test]
fn a_damaged_file_is_not_overwritten() {
    let path = folder("damaged");
    fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
    for bad in [
        "not json",
        "{\"format\":2,\"shares\":[]}",
        "{\"format\":1}",
        "{\"format\":1,\"shares\":[{\"id\":\"x\"}]}",
    ] {
        fs::write(&path, bad).expect("a file");
        assert_eq!(
            read(&path),
            Err(RecordError::Damaged(path.clone())),
            "{bad}"
        );
        assert_eq!(
            update(&path, now(), |shares| shares.push(entry('a', NOW, NOW))),
            Err(RecordError::Damaged(path.clone()))
        );
        assert_eq!(fs::read_to_string(&path).expect("the file"), bad);
    }
    let _ = fs::remove_dir_all(path.ancestors().nth(3).expect("the test folder"));
}

#[test]
fn two_writes_at_the_same_time_keep_both_records() {
    let path = folder("together");
    let letters: Vec<char> = "abcdefgh".chars().collect();
    std::thread::scope(|scope| {
        for letter in &letters {
            let path = path.clone();
            scope.spawn(move || {
                update(&path, now(), |shares| {
                    shares.push(entry(*letter, &utc_time(now()), "2027-01-01T00:00:00Z"));
                })
                .expect("a write");
            });
        }
    });
    assert_eq!(read(&path).expect("a record").len(), letters.len());
    let _ = fs::remove_dir_all(path.ancestors().nth(3).expect("the test folder"));
}

#[test]
fn no_file_is_an_empty_record() {
    assert_eq!(read(&folder("none")), Ok(Vec::new()));
}
