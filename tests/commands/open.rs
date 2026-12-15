//! `open` (10c; 10e, "Each command", "Each message" and 8): the page in
//! the cache folder and with `--out`, the browser through a fake program,
//! the messages of `open`, and the snapshot inside the page (12a, 14a).

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::harness::{Ran, TestRepo};

/// The program that opens the browser on this system (10c).
const BROWSER: &str = if cfg!(target_os = "macos") {
    "open"
} else {
    "xdg-open"
};

/// A `PATH` with a fake browser program first: it writes its arguments
/// to `tmp/browser.log`, then runs the body.
fn fake_browser(repo: &TestRepo, body: &str) -> OsString {
    let bin = repo.folder().join("tmp/fake-browser");
    fs::create_dir_all(&bin).expect("a folder");
    let log = repo.folder().join("tmp/browser.log");
    let text = bin.join("browser.text");
    fs::write(
        &text,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{}'\n{body}\n",
            log.display()
        ),
    )
    .expect("a script");
    let status = std::process::Command::new("/bin/cp")
        .arg(&text)
        .arg(bin.join(BROWSER))
        .status()
        .expect("cp runs");
    assert!(status.success());
    fs::set_permissions(bin.join(BROWSER), fs::Permissions::from_mode(0o755)).expect("a mode");
    let mut path = bin.into_os_string();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    path
}

fn browser_log(repo: &TestRepo) -> Option<String> {
    fs::read_to_string(repo.folder().join("tmp/browser.log")).ok()
}

/// The snapshot inside a page (12a, "The data inside the page").
fn snapshot_of(page: &str) -> Value {
    let start =
        page.find("id=\"ikarita-data\">").expect("the data block") + "id=\"ikarita-data\">".len();
    let end = start + page[start..].find("</script>").expect("its end");
    serde_json::from_str(&page[start..end]).expect("the snapshot parses")
}

fn pages_folder(repo: &TestRepo) -> PathBuf {
    let home = repo.folder().join("home");
    if cfg!(target_os = "macos") {
        home.join("Library/Caches/ikarita/pages")
    } else {
        home.join(".cache/ikarita/pages")
    }
}

/// The keys of the object at the indent, in the order of the text.
fn keys_at(text: &str, indent: usize) -> Vec<String> {
    let start = format!("{}\"", " ".repeat(indent));
    text.lines()
        .filter_map(|line| line.strip_prefix(&start))
        .filter(|rest| !rest.starts_with(' '))
        .filter_map(|rest| rest.split_once("\":").map(|(key, _)| key.to_owned()))
        .collect()
}

fn lines(ran: &Ran) -> Vec<&str> {
    ran.stdout.lines().collect()
}

#[test]
fn open_writes_the_page_in_the_cache_folder_and_opens_the_browser() {
    let repo = TestRepo::with_example("example-shop");
    let path = fake_browser(&repo, "exit 0");
    let ran = repo.run_with(&["open"], &[("PATH", &path)]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let out = lines(&ran);
    assert_eq!(out[0], "Opened the map of repo in the browser.");
    let page = Path::new(out[1]);
    assert!(
        page.is_absolute() && page.starts_with(pages_folder(&repo)),
        "{}",
        out[1]
    );
    assert!(out[1].ends_with(".html") && !out[1].contains('#'));
    assert_eq!(out[2], "Nothing to compare: HEAD is the first commit.");
    assert_eq!(out.len(), 3);
    assert_eq!(
        browser_log(&repo).as_deref(),
        Some(format!("{}\n", out[1]).as_str())
    );
    let mode = fs::metadata(page).expect("the page").permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let snapshot = snapshot_of(&fs::read_to_string(page).expect("the page"));
    assert_eq!(snapshot["mode"], "local");
    assert_eq!(snapshot["compared"]["case"], "first-commit");
    // The look is recorded: the next run compares with it, and finds no
    // older commit.
    repo.write("crates/shop-core/src/extra.rs", "//! More.\n");
    repo.commit_all();
    let again = repo.run_with(&["open", "--json"], &[("PATH", &path)]);
    let document: Value = serde_json::from_str(&again.stdout).expect("JSON");
    let open = &document["open"];
    assert_eq!(open["mode"], "local");
    assert_eq!(open["browser"], true);
    assert_eq!(open["lookRecorded"], true);
    assert_eq!(open["compared"]["case"], "look");
    assert_eq!(
        keys_at(&again.stdout, 4),
        [
            "mode",
            "page",
            "bytes",
            "browser",
            "repository",
            "commit",
            "uncommitted",
            "start",
            "compared",
            "comparedWords",
            "lookRecorded",
            "setup",
            "warnings"
        ]
    );
    assert_eq!(
        open["bytes"].as_u64(),
        fs::metadata(page).ok().map(|meta| meta.len())
    );
}

#[test]
fn a_browser_that_fails_still_gives_the_page_and_exit_0() {
    let repo = TestRepo::with_example("rust-one-crate");
    let path = fake_browser(&repo, "exit 1");
    let ran = repo.run_with(&["open"], &[("PATH", &path)]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let out = lines(&ran);
    assert_eq!(
        out[0],
        "The browser could not be opened. Open this file in a browser:"
    );
    assert!(Path::new(out[1]).is_file());
}

#[test]
fn a_browser_that_keeps_running_gives_a_result_after_5_seconds() {
    let repo = TestRepo::with_example("rust-one-crate");
    let path = fake_browser(&repo, "sleep 30");
    let started = std::time::Instant::now();
    let ran = repo.run_with(&["open"], &[("PATH", &path)]);
    let took = started.elapsed();
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(
        ran.stdout
            .starts_with("Opened the map of repo in the browser.\n")
    );
    assert!(
        took.as_secs_f64() >= 4.5 && took.as_secs_f64() < 20.0,
        "{took:?}"
    );
}

#[test]
fn in_ci_no_browser_starts() {
    let repo = TestRepo::with_example("rust-one-crate");
    let path = fake_browser(&repo, "exit 0");
    let ci = OsString::from("true");
    let ran = repo.run_with(&["open"], &[("PATH", &path), ("CI", &ci)]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(ran.stdout.starts_with("The browser could not be opened."));
    assert_eq!(browser_log(&repo), None);
}

#[test]
fn out_writes_the_mode_file_records_no_look_and_opens_no_browser() {
    let repo = TestRepo::with_example("example-shop");
    let path = fake_browser(&repo, "exit 0");
    let ran = repo.run_with(&["open", "--out", "../tmp/map.html"], &[("PATH", &path)]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let file = repo.folder().join("tmp/map.html");
    let bytes = fs::metadata(&file).expect("the file").len();
    assert_eq!(
        ran.stdout,
        format!(
            "Wrote the map of repo to ../tmp/map.html ({bytes} bytes).\nNothing to compare: HEAD is the first commit.\nThe page is not locked: each person who has this file can read the map.\n"
        )
    );
    assert_eq!(browser_log(&repo), None);
    assert!(!pages_folder(&repo).exists());
    let page = fs::read_to_string(&file).expect("the page");
    let snapshot = snapshot_of(&page);
    assert_eq!(snapshot["mode"], "file");
    // No look: a second page still has nothing to compare.
    let json = repo.run_with(
        &["open", "--out", "../tmp/map.html", "--json"],
        &[("PATH", &path)],
    );
    let document: Value = serde_json::from_str(&json.stdout).expect("JSON");
    assert_eq!(document["open"]["lookRecorded"], false);
    assert_eq!(document["open"]["browser"], Value::Null);
    assert_eq!(document["open"]["page"], file.to_string_lossy().as_ref());
}

#[test]
fn the_snapshot_follows_14a() {
    let repo = TestRepo::with_example("example-shop");
    repo.write("crates/shop-core/src/lib.rs.new", "x\n");
    let ran = repo.run(&["open", "--out", "../tmp/map.html", "open=crate:shop-api"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    let snapshot = snapshot_of(&page);
    let data = page.split("id=\"ikarita-data\">").nth(1).expect("the data");
    assert_eq!(
        keys_at(data, 2),
        [
            "snapshot",
            "tool",
            "made",
            "mode",
            "repository",
            "commit",
            "uncommitted",
            "start",
            "homeOpen",
            "now",
            "compared",
            "change",
            "levels",
            "neighbours",
            "ages",
            "codeLinks"
        ]
    );
    assert_eq!(snapshot["snapshot"], 1);
    assert_eq!(snapshot["start"], "open=crate:shop-api");
    assert_eq!(snapshot["uncommitted"], true);
    assert_eq!(
        snapshot["codeLinks"]["notCommitted"][0],
        "crates/shop-core/src/lib.rs.new"
    );
    assert_eq!(snapshot["levels"].as_array().map(Vec::len), Some(6));
    assert_eq!(snapshot["levels"][0]["open"], Value::Null);
    assert_eq!(snapshot["levels"][0]["data"]["facts"]["parts"], 9);
    assert_eq!(snapshot["neighbours"].as_array().map(Vec::len), Some(31));
    // 14a, "What a snapshot must never hold", 2 and 3: no absolute path,
    // no home folder.
    for text in [
        repo.folder().to_string_lossy().into_owned(),
        "/Users/".to_owned(),
        "/home/".to_owned(),
    ] {
        assert!(!data.contains(&text), "the snapshot holds {text}");
    }
}

#[test]
fn the_messages_of_open() {
    let repo = TestRepo::with_example("rust-one-crate");
    let error = |args: &[&str], env: &[(&str, &OsString)]| {
        let ran = repo.run_with(args, env);
        assert_eq!(ran.code, Some(2), "{args:?}");
        assert_eq!(ran.stdout, "");
        ran.stderr
    };
    assert_eq!(
        error(&["open", "view=tree"], &[]),
        "ikarita: the position 'view=tree' is not valid: 'tree' is not a view (structure, change, impact).\n"
    );
    assert_eq!(
        error(&["open", "sel=crate:none", "--out", "x.html"], &[]),
        "ikarita: the position 'sel=crate:none' is not valid: crate:none is not a part of this map.\n"
    );
    assert_eq!(
        error(&["open", "a=1", "b=2"], &[]),
        "ikarita: \"ikarita open\" takes one position and got 'b=2'. Put a position in single quotes. Run \"ikarita open --help\".\n"
    );
    assert_eq!(
        error(&["open", "--since", "nothing-here"], &[]),
        "ikarita: --since \"nothing-here\" is not a commit of this repository.\n"
    );
    assert_eq!(
        error(&["open", "--out"], &[]),
        "ikarita: the option --out needs a value. For example: ikarita open --out map.html.\n"
    );
    fs::create_dir_all(repo.root.join("docs/ikarita")).expect("the map folder");
    assert_eq!(
        error(&["open", "--out", "docs"], &[]),
        "ikarita: --out names a folder: docs. Give the path of a file, for example --out map.html.\n"
    );
    assert_eq!(
        error(&["open", "--out", "docs/ikarita/map.html"], &[]),
        "ikarita: --out cannot write in docs/ikarita/: ikarita owns this folder. Choose a file outside it.\n"
    );
    let empty = OsString::new();
    assert_eq!(
        error(&["open"], &[("HOME", &empty)]),
        "ikarita: the cache folder of the user cannot be found, because HOME is not set. Set HOME, or write the page with --out <file>.\n"
    );
    let json = repo.run_with(&["open", "--json", "view=tree"], &[]);
    let document: Value = serde_json::from_str(&json.stdout).expect("JSON");
    assert_eq!(document["error"]["code"], "bad-position");
}
