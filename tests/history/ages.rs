//! The age of each description (13b): the last change and the count
//! after it, a module written inside a file, a shallow clone, a
//! repository with no commit, and the time limit of a git call.

use std::fs;
use std::time::Duration;

use ikarita::history::{AgeState, DescriptionAge, History};

use crate::history::support::{Hist, VERSION, history};

/// The ages of the working folder of the repository.
pub fn ages(hist: &Hist) -> Vec<DescriptionAge> {
    let repository = hist.repository();
    let history = history(hist, &repository);
    let map = hist.map_now(&repository);
    let status = history.uncommitted().expect("the status");
    history.ages(&map, &status).all()
}

/// The ages with no cache, of one pass over the history.
pub fn in_one_pass(hist: &Hist) -> Vec<DescriptionAge> {
    let repository = hist.repository();
    let history = history(hist, &repository);
    let map = hist.map_now(&repository);
    let status = history.uncommitted().expect("the status");
    fs::remove_dir_all(hist.tool_folder().join("cache")).expect("the cache");
    let ages = history.ages(&map, &status);
    ages.always_in_one_pass().all()
}

/// The age of one part.
pub fn age_of(ages: &[DescriptionAge], part: &str) -> DescriptionAge {
    ages.iter()
        .find(|age| age.part.to_string() == part)
        .unwrap_or_else(|| panic!("no age of {part}: {ages:?}"))
        .clone()
}

#[test]
fn the_last_change_of_the_description_and_the_commits_after_it() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-02T09:00:00Z");
    let added = hist.rev("HEAD");
    // A line of the crate that is not its description (`main.rs` is the
    // binary part, D366).
    change_lib(&hist, "notes.len() + 0");
    hist.commit("2026-11-05T00:00:00Z");
    let age = &ages_of_one(&hist);
    assert_eq!(age.state, AgeState::Committed);
    assert_eq!(age.commit.as_deref(), Some(added.as_str()));
    assert_eq!(age.time, Some(1_793_610_000));
    assert_eq!((age.oldest, age.after), (Some(false), Some(1)));
    assert_eq!(
        age.words(),
        format!(
            "Description last changed on 2026-11-02 (commit {}). 1 commit changed this part after that.",
            &added[..7]
        )
    );
    let json = serde_json::to_string(age).expect("JSON");
    assert_eq!(
        json,
        format!(
            r#"{{"part":"crate:shop-notes","state":"committed","commit":"{added}","time":"2026-11-02T09:00:00Z","oldest":false,"after":1}}"#
        )
    );
    // The description of Cargo.toml changes: it is the newest change.
    let manifest = hist.repo.read("Cargo.toml").replace("Keeps", "Holds");
    hist.repo.write("Cargo.toml", &manifest);
    let changed = hist.commit("2026-11-06T00:00:00Z");
    let age = ages_of_one(&hist);
    assert_eq!(age.commit.as_deref(), Some(changed.as_str()));
    assert_eq!(age.after, Some(0));
    assert!(
        age.words()
            .ends_with("No commit changed this part after that.")
    );
    change_lib(&hist, "notes.len() + 1");
    hist.commit("2026-11-07T00:00:00Z");
    change_lib(&hist, "notes.len() + 2");
    hist.commit("2026-11-08T00:00:00Z");
    assert!(
        ages_of_one(&hist)
            .words()
            .ends_with("2 commits changed this part after that.")
    );
}

/// The age of the crate of `rust-one-crate`; its binary has the other.
fn ages_of_one(hist: &Hist) -> DescriptionAge {
    let all = ages(hist);
    assert_eq!(all.len(), 2);
    age_of(&all, "crate:shop-notes")
}

/// Changes the body of `count` in `src/lib.rs`.
pub fn change_lib(hist: &Hist, body: &str) {
    let lib = hist.repo.read("src/lib.rs");
    let at = lib.find("notes.len()").expect("the body of count");
    let end = at + lib[at..].find('\n').expect("a line end");
    hist.repo.write(
        "src/lib.rs",
        &format!("{}{body}{}", &lib[..at], &lib[end..]),
    );
}

#[test]
fn a_module_inside_a_file_counts_only_the_commits_that_change_its_lines() {
    let hist = Hist::with_example("rust-inline-module", "2026-11-01T00:00:00Z");
    let added = hist.rev("HEAD");
    // Lines added above the module only move it.
    let lib = hist.repo.read("src/lib.rs");
    hist.repo.write(
        "src/lib.rs",
        &lib.replacen("\n\n", "\n\n// The panel.\n\n", 1),
    );
    hist.commit("2026-11-02T00:00:00Z");
    let lib = hist.repo.read("src/lib.rs");
    hist.repo.write(
        "src/lib.rs",
        &lib.replace("pub fn clock() {}", "pub fn clock() -> u8 { 0 }"),
    );
    hist.commit("2026-11-03T00:00:00Z");
    let ages = ages(&hist);
    let panel = age_of(&ages, "module:shop-admin::panel");
    assert_eq!(panel.commit.as_deref(), Some(added.as_str()));
    assert_eq!(panel.after, Some(1));
    // Each part with a description has an age, sorted by part; a part
    // with no description has none.
    let parts: Vec<String> = ages.iter().map(|age| age.part.to_string()).collect();
    let mut sorted = parts.clone();
    sorted.sort();
    assert_eq!(parts, sorted);
    assert!(!parts.contains(&"module:shop-admin::admin".to_owned()));
    assert!(parts.contains(&"module:shop-admin::store".to_owned()));
}

#[test]
fn in_a_shallow_clone_on_or_before_the_oldest_commit() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    hist.repo.write("src/main.rs", "fn main() {}\n");
    hist.commit("2026-11-04T00:00:00Z");
    let url = format!("file://{}", hist.root().display());
    let clone = hist.repo.folder().join("clone");
    let clone_text = clone.to_string_lossy().into_owned();
    hist.repo
        .git(&["clone", "-q", "--depth", "1", &url, &clone_text]);
    let repository = hist.repository_in(&clone);
    let history = history(&hist, &repository);
    let map = hist.map_now(&repository);
    let ages = history
        .ages(&map, &history.uncommitted().expect("the status"))
        .all();
    let age = &ages[0];
    let head = hist.rev("HEAD");
    assert_eq!(age.commit.as_deref(), Some(head.as_str()));
    assert_eq!((age.oldest, age.after), (Some(true), Some(0)));
    assert_eq!(
        age.words(),
        format!(
            "Description last changed on or before 2026-11-04 (commit {}, the oldest commit in this clone). No commit changed this part after that.",
            &head[..7]
        )
    );
}

#[test]
fn with_no_commit_each_description_is_not_committed() {
    let hist = Hist::new();
    hist.repo
        .copy(&crate::harness::example("rust-one-crate").join("repo"));
    let ages = ages(&hist);
    assert_eq!(ages.len(), 2);
    for age in &ages {
        assert_eq!(age.state, AgeState::NotCommitted);
        assert_eq!(
            (age.commit.as_deref(), age.time, age.oldest, age.after),
            (None, None, None, None)
        );
        assert_eq!(age.words(), "Description changed, not committed.");
    }
}

#[test]
fn a_git_call_that_does_not_stop_in_its_limit_gives_an_unknown_age() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let real = ikarita_exec::find_program("git", std::env::var_os("PATH").as_deref())
        .expect("git on the PATH");
    let bin = hist.repo.folder().join("slow-bin");
    fs::create_dir_all(&bin).expect("a folder");
    let script = bin.join("git");
    // `git log -L` never stops; each other call is the real git.
    crate::executable::write_executable(
        &script,
        format!(
            "#!/bin/sh\nfor arg in \"$@\"; do case \"$arg\" in -L*) exec sleep 600;; esac; done\nexec '{}' \"$@\"\n",
            real.display()
        ),
    );
    let mut env = hist.env();
    let mut path = bin.into_os_string();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    env.retain(|(key, _)| key != "PATH");
    env.push(("PATH".into(), path));
    let repository =
        ikarita::repository::Repository::open(hist.root(), &env).expect("a repository");
    let history = History::new(&repository, &env, VERSION)
        .expect("a history")
        .with_age_limit(Duration::from_secs(1));
    let map = hist.map_now(&repository);
    let ages = history
        .ages(&map, &history.uncommitted().expect("the status"))
        .all();
    assert_eq!(ages.len(), 2);
    assert!(ages.iter().all(|age| age.state == AgeState::Unknown));
    let age = age_of(&ages, "crate:shop-notes");
    assert_eq!(age.words(), "The age of the description is not known.");
    let json = serde_json::to_string(&age).expect("JSON");
    assert_eq!(
        json,
        r#"{"part":"crate:shop-notes","state":"unknown","commit":null,"time":null,"oldest":null,"after":null}"#
    );
}

/// A page that is written before git answered does not say that git cannot
/// give the age (D1090).
#[test]
fn an_age_that_git_did_not_give_yet_has_words_of_its_own() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let repository = hist.repository();
    let history = history(&hist, &repository);
    let map = hist.map_now(&repository);
    let ages = history.ages(&map, &history.uncommitted().expect("the status"));
    let early = ages.until_now();
    assert_eq!(early.len(), ages.all().len());
    let age = age_of(&early, "crate:shop-notes");
    assert_eq!(age.state, AgeState::NotRead);
    assert_eq!(
        age.words(),
        "The age of the description was not ready for this page."
    );
    let json = serde_json::to_value(&age).expect("JSON");
    assert_eq!(json["state"], "not-read");
    assert!(!ages.until_now().contains(&age));
}
