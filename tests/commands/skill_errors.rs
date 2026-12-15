//! The failures of `ikarita skill` (10d "The messages of skill", 10e):
//! no `HOME`, a target that cannot be written, and the usage errors. Each
//! run is in a folder with no git.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::harness::TestRepo;
use super::skill::{agents, home, json, put, ran_of, skill, text_of_version};

#[test]
fn no_home() {
    let repo = TestRepo::new();
    let message = "HOME is not set. Give the folder with --dir <folder>.";
    for home in [None, Some("")] {
        let run = |args: &[&str]| {
            let mut command = repo.command(args);
            command.current_dir(repo.folder().join("tmp"));
            match home {
                None => command.env_remove("HOME"),
                Some(value) => command.env("HOME", value),
            };
            ran_of(command.output().expect("the binary runs"))
        };
        let text = run(&["skill"]);
        let json = run(&["skill", "--json"]);
        super::messages::assert_error(&text, &json, "no-home", message);
    }
}

#[test]
fn a_target_that_cannot_be_written_fails() {
    let repo = TestRepo::new();
    let skills = home(&repo).join(".agents/skills");
    fs::create_dir_all(&skills).expect("the folders");
    fs::set_permissions(&skills, fs::Permissions::from_mode(0o555)).expect("read-only");
    let ran = skill(&repo, &["skill"]);
    let json_ran = skill(&repo, &["skill", "--json"]);
    fs::set_permissions(&skills, fs::Permissions::from_mode(0o755)).expect("writable");
    if ran.code == Some(0) {
        super::harness::note("this user can write in a read-only folder");
        return;
    }
    assert_eq!(ran.code, Some(2));
    let message = format!(
        "could not write {} (Permission denied).",
        agents(&repo).display()
    );
    assert_eq!(ran.stderr, format!("ikarita: {message}\n"));
    assert_eq!(json_ran.code, Some(2));
    let target = &json(&json_ran)["skill"]["targets"][0];
    assert_eq!(target["result"], "failed");
    assert_eq!(target["message"], message);
    assert!(!agents(&repo).exists());
    // A file of the tool in a read-only folder: the update fails, and the
    // file keeps its bytes.
    let old = text_of_version("0.0.9");
    put(&agents(&repo), &old);
    let folder = agents(&repo).parent().expect("a folder").to_path_buf();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).expect("read-only");
    let ran = skill(&repo, &["skill", "--json"]);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).expect("writable");
    if ran.code == Some(0) {
        super::harness::note("this user can write in a read-only folder");
        return;
    }
    assert_eq!(ran.code, Some(2));
    let target = &json(&ran)["skill"]["targets"][0];
    assert_eq!(
        (target["result"].as_str(), target["before"].as_str()),
        (Some("failed"), Some("0.0.9"))
    );
    assert_eq!(fs::read_to_string(agents(&repo)).expect("the file"), old);
}

#[test]
fn the_usage_errors_of_skill() {
    let repo = TestRepo::new();
    for (args, message) in [
        (
            &["skill", "--print", "--dir", "x"][..],
            "--print cannot go with --dir. Run \"ikarita skill --help\".",
        ),
        (
            &["skill", "--dir"],
            "the option --dir needs a value. For example: ikarita skill --dir ~/.config/example-tool/skills.",
        ),
        (
            &["skill", "--dir="],
            "the option --dir needs a value. For example: ikarita skill --dir ~/.config/example-tool/skills.",
        ),
        (
            &["skill", "--dir", "a", "--dir", "b"],
            "the option --dir is given two times. Give it one time.",
        ),
        (
            &["skill", "extra"],
            "\"ikarita skill\" takes no argument and got 'extra'. Run \"ikarita skill --help\".",
        ),
        (
            &["skill", "--dry-run"],
            "unknown option '--dry-run' for \"ikarita skill\". Run \"ikarita skill --help\".",
        ),
    ] {
        let text = skill(&repo, args);
        let mut with_json = args.to_vec();
        with_json.push("--json");
        let json = skill(&repo, &with_json);
        super::messages::assert_error(&text, &json, "usage", message);
    }
    assert!(fs::read_dir(home(&repo)).expect("home").next().is_none());
}

#[test]
fn a_fifo_at_skill_md_is_refused_with_no_wait() {
    let repo = TestRepo::with_example("example-shop");
    fs::create_dir_all(agents(&repo).parent().expect("a folder")).expect("the folders");
    let made = std::process::Command::new("mkfifo")
        .arg(agents(&repo))
        .status()
        .expect("mkfifo runs");
    assert!(made.success());
    let ran = super::skill_map::run_limited(repo.command(&["skill"]));
    assert_eq!(ran.code, Some(2));
    assert!(
        ran.stderr.ends_with("it is not a regular file.\n"),
        "{}",
        ran.stderr
    );
    let ran = super::skill_map::run_limited(repo.command(&["map", "--dry-run"]));
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
}

#[test]
fn a_socket_at_skill_md_is_refused() {
    // The path of a socket is short (104 bytes on macOS), so the folder of
    // --dir is a new folder in /tmp.
    let repo = TestRepo::new();
    let short = std::path::PathBuf::from(format!("/tmp/ikr-{}", std::process::id()));
    let target = short.join("ikarita/SKILL.md");
    fs::create_dir_all(target.parent().expect("a folder")).expect("the folders");
    let listener = std::os::unix::net::UnixListener::bind(&target);
    let ran = listener.as_ref().ok().map(|_| {
        skill(
            &repo,
            &["skill", "--json", "--dir", short.to_str().expect("UTF-8")],
        )
    });
    let _ = fs::remove_dir_all(&short);
    let ran = ran.expect("a socket");
    assert_eq!(ran.code, Some(2));
    assert!(
        ran.stderr.ends_with("it is not a regular file.\n"),
        "{}",
        ran.stderr
    );
    assert_eq!(json(&ran)["skill"]["targets"][0]["result"], "refused");
}
