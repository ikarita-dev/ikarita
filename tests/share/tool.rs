//! The tool in the tests of `share` and `unshare`: the test repositories
//! of the tests of the commands (16b), each run with `CI=true` and with
//! `--service` or a local address in the variable of the service, so that
//! no test ever sends a request to the default service.

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use ikarita_share::{KEY_LEN, Key};

use super::fake::closed_port;
use crate::harness::{Ran, TestRepo, example};

/// The name of the variable of the service.
fn service_variable() -> String {
    format!("{}_SHARE_SERVICE", ikarita_model::NAME.to_ascii_uppercase())
}

/// Runs the tool in the repository with `CI=true`, and with the variable
/// of the service set to a port of `localhost` where nothing listens.
pub fn run(repo: &TestRepo, args: &[&str]) -> Ran {
    let guard = OsString::from(format!("http://127.0.0.1:{}", closed_port()));
    let ci = OsString::from("true");
    repo.run_with(args, &[("CI", &ci), (&service_variable(), &guard)])
}

/// `<name>-before` committed, then `<name>` committed over it: the
/// compared point of `--since HEAD~1`.
pub fn before_and_after(name: &str) -> TestRepo {
    let repo = TestRepo::with_example(&format!("{name}-before"));
    repo.git(&["rm", "-r", "-q", "--", "."]);
    repo.copy(&example(name).join("repo"));
    repo.commit_all();
    repo
}

/// A small Rust crate, committed: a quick map.
pub fn tiny_repo() -> TestRepo {
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("src/lib.rs", "//! A tiny crate.\npub fn f() {}\n");
    repo.commit_all();
    repo
}

/// A crate whose description is 25 000 lines of random text: its locked
/// snapshot is larger than 2 MiB.
pub fn big_repo() -> TestRepo {
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"big\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    let mut random = [0_u8; 45];
    let mut text = String::new();
    for _ in 0..25_000 {
        getrandom::fill(&mut random).expect("random bytes");
        text.push_str("//! ");
        text.push_str(&base64url(&random));
        text.push('\n');
    }
    text.push_str("pub fn f() {}\n");
    repo.write("src/lib.rs", &text);
    repo.commit_all();
    repo
}

/// The record of shares in the data folder of the test (14c).
pub fn record_file(repo: &TestRepo) -> PathBuf {
    let home = repo.folder().join("home");
    let data = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        home.join(".local/share")
    };
    data.join(ikarita_model::NAME).join("shares.json")
}

/// The record as JSON.
pub fn record(repo: &TestRepo) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(record_file(repo)).expect("the record")).expect("JSON")
}

/// The parts of a link: the address of the share, the text of the key,
/// and the position after it (empty for home).
pub fn link_parts(link: &str) -> (String, String, String) {
    let (url, after) = link.split_once("#k=").expect("a key in the link");
    let (key, position) = after.split_once('&').unwrap_or((after, ""));
    (url.to_owned(), key.to_owned(), position.to_owned())
}

/// The key of a link (base64url with no padding).
pub fn key_of(text: &str) -> Key {
    let bytes = from_base64url(text);
    let bytes: [u8; KEY_LEN] = bytes.try_into().expect("32 bytes");
    Key::from_bytes(bytes)
}

/// The snapshot inside the page of `open --out` (12a): the data block
/// with each `<` written back as `<`, and the LF at the end (14d).
pub fn snapshot_of_page(page: &str) -> String {
    let marker = "-data\">";
    let start = page.find(marker).expect("the data block") + marker.len();
    let end = start + page[start..].find("</script>").expect("its end");
    format!("{}\n", page[start..end].replace("\\u003c", "<"))
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn base64url(bytes: &[u8]) -> String {
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let value = chunk.iter().enumerate().fold(0_u32, |value, (at, byte)| {
            value | u32::from(*byte) << (16 - 8 * at)
        });
        for at in 0..=chunk.len() {
            text.push(char::from(
                ALPHABET[((value >> (18 - 6 * at)) & 63) as usize],
            ));
        }
    }
    text
}

fn from_base64url(text: &str) -> Vec<u8> {
    let mut bits = 0_u32;
    let mut count = 0;
    let mut bytes = Vec::new();
    for c in text.bytes() {
        let value = ALPHABET.iter().position(|a| *a == c).expect("base64url") as u32;
        bits = (bits << 6) | value;
        count += 6;
        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count) as u8);
            bits &= (1 << count) - 1;
        }
    }
    bytes
}

/// Writes the record with these shares (each `(id, service, token,
/// expires)`), as `share` writes it.
pub fn write_record(repo: &TestRepo, shares: &[(&str, &str, &str, &str)]) {
    let items: Vec<serde_json::Value> = shares
        .iter()
        .map(|(id, service, token, expires)| {
            serde_json::json!({
                "id": id,
                "service": service,
                "deleteToken": token,
                "created": "2026-12-01T00:00:00Z",
                "expires": expires,
                "repository": "repo",
                "commit": null,
            })
        })
        .collect();
    let file = record_file(repo);
    fs::create_dir_all(file.parent().expect("a folder")).expect("a folder");
    let text = serde_json::to_string_pretty(&serde_json::json!({ "format": 1, "shares": items }))
        .expect("JSON");
    fs::write(file, format!("{text}\n")).expect("the record");
}
