//! The tests of the task `view`: the files that it writes and the check of
//! a written view (16a, 16b).

use std::fs;
use std::path::{Path, PathBuf};

use super::{VERSION, check, site_files, view_files, write};
use crate::site::projects::PROJECTS_VERSION;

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
    for (path, bytes) in view_files(VERSION)
        .into_iter()
        .chain(site_files(&root(), VERSION).expect("site"))
    {
        assert_eq!(fs::read(out.join(&path)).expect("a file"), bytes, "{path}");
    }
    let stopped = fs::read_to_string(out.join("site/stopped.html")).expect("stopped");
    // Only the tokens of the service stay: the date and the report line.
    assert!(stopped.contains("{{DATE}}"));
    let privacy = fs::read_to_string(out.join("site/privacy.html")).expect("privacy");
    assert!(privacy.contains("{{REPORT}}"));
    for (path, bytes) in site_files(&root(), VERSION).expect("site") {
        let Ok(text) = String::from_utf8(bytes) else {
            // A font or a picture.
            continue;
        };
        let rest = text.replace("{{DATE}}", "").replace("{{REPORT}}", "");
        assert!(!rest.contains("{{"), "{path} has a token");
        // No inline script and no inline style (14e).
        assert!(
            !rest.contains("<style") && !rest.contains("style=\""),
            "{path}"
        );
        assert!(
            rest.matches("<script").count()
                == rest.matches("<script src=").count()
                    // The data block of the live map is not a script that runs.
                    + rest.matches("<script type=\"application/json\"").count(),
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

fn copy_folder(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("a folder");
    for entry in fs::read_dir(from).expect("the sources") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_folder(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copied");
        }
    }
}

/// A scratch repository with the sources of the site of this repository
/// and the view and the site that the task writes from them.
fn written_repo(name: &str) -> PathBuf {
    let repo = scratch(name);
    copy_folder(
        &root().join("share-service/site"),
        &repo.join("share-service/site"),
    );
    // The view of the maps of the projects, which can be an older one.
    let old = format!("share-service/assets/v/{PROJECTS_VERSION}");
    copy_folder(&root().join(&old), &repo.join(&old));
    assert!(write(&repo, VERSION, None).expect("written").is_empty());
    repo
}

#[test]
fn the_check_passes_on_the_written_view_and_site() {
    let repo = written_repo("check-good");
    assert_eq!(
        check(&repo, VERSION).expect("checked"),
        Vec::<String>::new()
    );
    assert_eq!(check(&repo, "0.0.1").expect("checked").len(), 1);
    fs::remove_dir_all(repo).ok();
}

#[test]
fn the_check_finds_a_changed_a_missing_and_an_extra_file_of_the_view() {
    let repo = written_repo("check-view");
    let folder = repo.join("share-service/assets/v").join(VERSION);
    fs::write(folder.join("view.css"), "changed").expect("written");
    fs::remove_file(folder.join("view.js")).expect("removed");
    fs::write(folder.join("extra.js"), "").expect("written");
    let findings = check(&repo, VERSION).expect("checked");
    let view = format!("share-service/assets/v/{VERSION}");
    assert_eq!(
        findings,
        [
            format!("{view}/view.css: not the bytes of the view of this build"),
            format!("{view}/view.js: missing"),
            format!("{view}/extra.js: not a file of the view"),
        ]
    );
    fs::remove_dir_all(repo).ok();
}

#[test]
fn a_missing_folder_gives_findings_not_an_error() {
    let repo = written_repo("check-missing");
    let assets = repo.join("share-service/assets");
    fs::remove_dir_all(assets.join("site")).expect("removed");
    let findings = check(&repo, VERSION).expect("checked");
    let site = site_files(&repo, VERSION).expect("site");
    assert_eq!(findings.len(), site.len(), "{findings:?}");
    for (path, _) in &site {
        let missing = format!("share-service/assets/{path}: missing");
        assert!(findings.contains(&missing), "{findings:?}");
    }
    // Only the view of this build: the maps of the projects can need an older one.
    fs::remove_dir_all(assets.join("v").join(VERSION)).expect("removed");
    let findings = check(&repo, VERSION).expect("checked");
    assert_eq!(findings.len(), site.len() + view_files(VERSION).len());
    fs::remove_dir_all(repo).ok();
}

#[test]
fn the_check_finds_a_changed_source_and_an_extra_file_of_the_site() {
    let repo = written_repo("check-site");
    // A source of the site that changed after the task wrote the site.
    let home = repo.join("share-service/site/home.html");
    let text = fs::read_to_string(&home).expect("the home page");
    fs::write(&home, format!("{text}<!-- changed -->\n")).expect("written");
    fs::write(repo.join("share-service/assets/site/old.html"), "").expect("written");
    fs::write(repo.join("share-service/assets/site/img/old.webp"), "").expect("written");
    assert_eq!(
        check(&repo, VERSION).expect("checked"),
        [
            "share-service/assets/site/home.html: not the bytes of the site of this build",
            "share-service/assets/site/img/old.webp: not a file of the site",
            "share-service/assets/site/old.html: not a file of the site",
        ]
    );
    fs::remove_dir_all(repo).ok();
}
