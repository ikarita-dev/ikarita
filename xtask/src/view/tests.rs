//! The tests of the task `view`: the files that it writes and the check of
//! a written view (16a, 16b).

use std::fs;
use std::path::{Path, PathBuf};

use super::{VERSION, check, site_files, view_files, write};

/// The root of the repository: the sources of the site are read there.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the root")
        .to_path_buf()
}

/// A new empty folder of a test.
fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("xtask-view-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder");
    folder
}

#[test]
fn the_task_writes_the_view_and_the_site() {
    let out = scratch("write");
    assert!(
        write(&root(), VERSION, Some(&out))
            .expect("written")
            .is_empty()
    );
    for (path, text) in view_files(VERSION)
        .into_iter()
        .chain(site_files(&root(), VERSION).expect("site"))
    {
        assert_eq!(
            fs::read_to_string(out.join(&path)).expect("a file"),
            text,
            "{path}"
        );
    }
    let stopped = fs::read_to_string(out.join("site/stopped.html")).expect("stopped");
    // Only the tokens of the service stay: the date and the report line.
    assert!(stopped.contains("{{DATE}}"));
    let home = fs::read_to_string(out.join("site/home.html")).expect("home");
    assert!(home.contains("{{REPORT}}"));
    for (path, text) in site_files(&root(), VERSION).expect("site") {
        let rest = text.replace("{{DATE}}", "").replace("{{REPORT}}", "");
        assert!(!rest.contains("{{"), "{path} has a token");
        // No inline script and no inline style (14e).
        assert!(
            !rest.contains("<style") && !rest.contains("style=\""),
            "{path}"
        );
        assert!(
            rest.matches("<script").count() == rest.matches("<script src=").count(),
            "{path}"
        );
    }
    fs::remove_dir_all(out).ok();
}

#[test]
fn the_task_refuses_another_version() {
    let out = scratch("other");
    let findings = write(&root(), "0.0.1", Some(&out)).expect("ran");
    assert_eq!(findings.len(), 1);
    assert!(
        fs::read_dir(&out).expect("the folder").next().is_none(),
        "nothing written"
    );
    fs::remove_dir_all(out).ok();
}

#[test]
fn the_check_finds_a_changed_a_missing_and_an_extra_file() {
    let repo = scratch("check");
    fs::create_dir_all(repo.join("share-service")).expect("a folder");
    let assets = repo.join("share-service/assets");
    for (path, text) in view_files(VERSION) {
        let file = assets.join(path);
        fs::create_dir_all(file.parent().expect("a parent")).expect("a folder");
        fs::write(file, text).expect("written");
    }
    assert!(check(&repo, VERSION).expect("checked").is_empty());
    let folder = assets.join("v").join(VERSION);
    fs::write(folder.join("view.css"), "changed").expect("written");
    fs::remove_file(folder.join("view.js")).expect("removed");
    fs::write(folder.join("extra.js"), "").expect("written");
    let findings = check(&repo, VERSION).expect("checked");
    assert_eq!(findings.len(), 3, "{findings:?}");
    assert_eq!(check(&repo, "0.0.1").expect("checked").len(), 1);
    fs::remove_dir_all(repo).ok();
}
