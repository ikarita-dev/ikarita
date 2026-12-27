//! The ages of the descriptions in the page of the local server (13b): the
//! page does not wait for them. A stand-in of `git` counts the calls that
//! read the history of lines.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::harness::TestRepo;
use super::served::{Server, page_of, start, stop};

/// The repository with a `git` first on the `PATH` that writes each call
/// for an age to a file; with `slow`, such a call never ends.
struct Counted {
    repo: TestRepo,
    log: PathBuf,
}

impl Counted {
    fn new(slow: bool) -> Counted {
        let repo = TestRepo::with_example("rust-module-files");
        repo.commit_all();
        let real = ikarita_exec::find_program("git", std::env::var_os("PATH").as_deref())
            .expect("git on the PATH");
        let log = repo.folder().join("calls");
        let bin = repo.folder().join("count-bin");
        fs::create_dir_all(&bin).expect("a folder");
        let end = if slow { "exec sleep 600" } else { ":" };
        super::executable::write_executable(
            &bin.join("git"),
            format!(
                "#!/bin/sh\nfor arg in \"$@\"; do case \"$arg\" in -L*|--count) echo $$ >> '{}'; {end};; esac; done\nexec '{}' \"$@\"\n",
                log.display(),
                real.display()
            ),
        );
        Counted { repo, log }
    }

    fn start(&self) -> (Server, String) {
        let path = std::env::var("PATH").expect("a PATH");
        let bin = self.repo.folder().join("count-bin");
        let path = format!("{}:{path}", bin.display());
        let (child, first, _) = start(&self.repo, &["open"], &[("PATH", &path)]);
        (child, first)
    }

    /// The process ids of the calls for an age.
    fn calls(&self) -> Vec<String> {
        let text = fs::read_to_string(&self.log).unwrap_or_default();
        text.lines().map(str::to_owned).collect()
    }
}

fn until(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(60), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn body(answer: &str) -> &str {
    answer.split_once("\r\n\r\n").expect("an answer").1
}

const PART: &str = "module:shop-files::billing::lines";

#[test]
fn the_first_page_asks_git_for_no_age_and_a_card_only_for_its_own() {
    let counted = Counted::new(false);
    let (child, first) = counted.start();
    let get = page_of(&first);
    assert!(get("/", false).contains("\"ages\":[]"));
    assert_eq!(counted.calls().len(), 0);
    let path = format!("/age/{}", PART.replace(':', "%3A"));
    for _ in 0..2 {
        let age = get(&path, true);
        assert!(age.starts_with("HTTP/1.1 200"), "{age}");
        assert!(body(&age).contains("\"after\":0"), "{age}");
        // The last change and the count after it, one time.
        assert_eq!(counted.calls().len(), 2);
    }
    // A part of the map with no text, and names that are not in the map.
    assert_eq!(body(&get("/age/external:serde", true)), "");
    for name in ["module:none", "--all", "..%2F..", "%FF", ""] {
        let answer = get(&format!("/age/{name}"), true);
        assert!(answer.starts_with("HTTP/1.1 404"), "{name}: {answer}");
    }
    assert!(get(&path, false).starts_with("HTTP/1.1 403"));
    assert!(get("/ages", false).starts_with("HTTP/1.1 403"));
    assert_eq!(counted.calls().len(), 2);
    assert_eq!(stop(child), Some(0));
}

/// A file needs all ages: one pass over the history gives them, and no part
/// has calls of its own (D1091).
#[test]
fn a_file_of_many_parts_asks_git_for_no_part_alone() {
    let counted = Counted::new(false);
    let mut modules = counted.repo.read("src/lib.rs");
    for at in 0..60 {
        let text = format!("//! The part {at}.\n\npub fn run() {{}}\n");
        counted.repo.write(&format!("src/many{at}.rs"), &text);
        modules.push_str(&format!("pub mod many{at};\n"));
    }
    counted.repo.write("src/lib.rs", &modules);
    counted.repo.commit_all();
    let path = std::env::var("PATH").expect("a PATH");
    let bin = counted.repo.folder().join("count-bin");
    let path = std::ffi::OsString::from(format!("{}:{path}", bin.display()));
    let args = ["open", "--out", "out.html"];
    let ran = counted.repo.run_with(&args, &[("PATH", &path)]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let page = counted.repo.read("out.html");
    assert!(page.matches("\"state\":\"committed\"").count() >= 60);
    assert_eq!(counted.calls(), Vec::<String>::new());
}

/// The button Share sends the ages of `/ages`: the same as in a file.
#[test]
fn all_ages_for_a_share_are_the_ones_of_a_file() {
    let counted = Counted::new(false);
    counted
        .repo
        .write("src/billing/lines.rs", "//! Another text.\n");
    let ran = counted.repo.run(&["open", "--out", "out.html"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let file = counted.repo.read("out.html");
    fs::remove_dir_all(counted.repo.root.join(".git/ikarita")).expect("the cache");
    let (child, first) = counted.start();
    let ages = page_of(&first)("/ages", true);
    let shared: Value = serde_json::from_str(body(&ages)).expect("JSON");
    let text = file
        .split_once("\"ages\":")
        .expect("the ages of the file")
        .1;
    let of_file = serde_json::Deserializer::from_str(text).into_iter::<Value>();
    let of_file = of_file.take(1).next().expect("a list").expect("JSON");
    assert_eq!(shared["ages"], of_file);
    let has = |key: &str, value: &str| {
        let ages = of_file.as_array().expect("a list");
        ages.iter().any(|age| age[key] == value)
    };
    assert!(has("part", PART) && has("state", "not-committed") && has("state", "committed"));
    assert_eq!(stop(child), Some(0));
}

/// After the first picture the server makes the ages by itself; the next
/// `open` of the same commit asks for none.
#[test]
fn the_background_makes_the_missing_ages_and_keeps_them() {
    let counted = Counted::new(false);
    let (child, first) = counted.start();
    page_of(&first)("/reasons", true);
    let cache = counted.repo.root.join(".git/ikarita/cache");
    let kept = || {
        let folders = fs::read_dir(&cache).into_iter().flatten().flatten();
        let mut files =
            folders.flat_map(|folder| fs::read_dir(folder.path()).into_iter().flatten());
        files.any(|file| {
            let name = file.expect("a file").file_name();
            let name = name.to_string_lossy();
            name.starts_with("ages-") && name.ends_with(".json")
        })
    };
    until("no ages are kept", kept);
    let calls = counted.calls().len();
    assert!(calls > 2);
    assert_eq!(stop(child), Some(0));
    let (child, first) = counted.start();
    assert!(page_of(&first)("/", false).contains(PART));
    page_of(&first)("/ages", true);
    assert_eq!(counted.calls().len(), calls);
    assert_eq!(stop(child), Some(0));
}

#[test]
fn the_background_and_its_calls_stop_with_the_server() {
    let counted = Counted::new(true);
    let (child, first) = counted.start();
    page_of(&first)("/reasons", true);
    until("no call starts", || !counted.calls().is_empty());
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::sleep(Duration::from_millis(300));
    let calls = counted.calls();
    assert!(calls.len() <= (cores.min(8) / 2).max(1), "{calls:?}");
    assert_eq!(stop(child), Some(0));
    for id in calls {
        let alive = || {
            let alive = std::process::Command::new("/bin/kill")
                .args(["-0", &id])
                .output();
            alive.expect("kill runs").status.success()
        };
        until("a call of git still runs", || !alive());
    }
}
