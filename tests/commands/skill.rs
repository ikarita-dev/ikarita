//! `ikarita skill` (15, 10c; 10e "The tests of the skill", 6 and 7, and
//! "skill"): `--print`, the installation in a temporary `HOME`, the lines,
//! the JSON and the exit codes. Each run is in a folder with no git.

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::harness::{Ran, TestRepo, ran, with_spec_version};

/// The skill text of the binary, with the version of the build.
pub fn skill_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/spec/15-skill.md");
    let spec = fs::read_to_string(path).expect("the spec file");
    let open = "````markdown\n";
    let start = spec.find(open).expect("the block") + open.len();
    let end = start + spec[start..].find("\n````\n").expect("its end") + 1;
    spec[start..end].replace(
        "ikarita-version: \"0.1.0\"",
        &format!("ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION")),
    )
}

/// The skill text with another version in its mark.
pub fn text_of_version(version: &str) -> String {
    skill_text().replace(
        &format!("ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION")),
        &format!("ikarita-version: \"{version}\""),
    )
}

pub fn home(repo: &TestRepo) -> PathBuf {
    repo.folder().join("home")
}

/// The default target of `~/.agents`.
pub fn agents(repo: &TestRepo) -> PathBuf {
    home(repo).join(".agents/skills/ikarita/SKILL.md")
}

/// The default target of `~/.claude`.
pub fn claude(repo: &TestRepo) -> PathBuf {
    home(repo).join(".claude/skills/ikarita/SKILL.md")
}

/// Runs the binary in `tmp/`, a folder with no git.
pub fn skill(repo: &TestRepo, args: &[&str]) -> Ran {
    let output = repo
        .command(args)
        .current_dir(repo.folder().join("tmp"))
        .output()
        .expect("the binary runs");
    ran(output)
}

fn put(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("a folder")).expect("the folders");
    fs::write(path, text).expect("a file");
}

fn installed(path: &Path) -> String {
    format!(
        "Installed the skill for ikarita 0.1.0 at {}/SKILL.md.\n",
        path.parent().expect("a folder").display()
    )
}

fn json(ran: &Ran) -> Value {
    serde_json::from_str(&ran.stdout).expect("JSON")
}

#[test]
fn print_gives_the_text_and_installs_nothing() {
    let repo = TestRepo::new();
    let ran = skill(&repo, &["skill", "--print"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    assert_eq!(ran.stdout, skill_text());
    assert_eq!(
        with_spec_version(&ran.stdout),
        with_spec_version(&skill_text())
    );
    let ran = skill(&repo, &["skill", "--json", "--print"]);
    assert_eq!(ran.code, Some(0));
    let text = serde_json::to_string(&skill_text()).expect("a string");
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        ran.stdout,
        format!(
            "{{\n  \"skill\": {{\n    \"version\": \"{version}\",\n    \"text\": {text},\n    \"targets\": [],\n    \"warnings\": []\n  }}\n}}\n"
        )
    );
    assert!(fs::read_dir(home(&repo)).expect("home").next().is_none());
    // `--print` needs no HOME.
    let output = repo
        .command(&["skill", "--print"])
        .env_remove("HOME")
        .output()
        .expect("the binary runs");
    assert_eq!(ran_of(output).stdout, skill_text());
}

fn ran_of(output: std::process::Output) -> Ran {
    ran(output)
}

#[test]
fn one_target_with_no_claude_folder() {
    let repo = TestRepo::new();
    let ran = skill(&repo, &["skill"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    assert_eq!(with_spec_version(&ran.stdout), installed(&agents(&repo)));
    assert_eq!(
        fs::read_to_string(agents(&repo)).expect("the skill"),
        skill_text()
    );
    let meta = fs::metadata(agents(&repo)).expect("the skill");
    assert_eq!(meta.permissions().mode() & 0o777, 0o644);
    assert!(!home(&repo).join(".claude").exists());
    let names: Vec<_> = fs::read_dir(agents(&repo).parent().expect("a folder"))
        .expect("the folder")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(names, ["SKILL.md"], "no temporary file stays");
}

#[test]
fn two_targets_with_a_claude_folder_and_a_second_run() {
    let repo = TestRepo::new();
    fs::create_dir(home(&repo).join(".claude")).expect("the folder");
    let ran = skill(&repo, &["skill"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(
        with_spec_version(&ran.stdout),
        format!("{}{}", installed(&claude(&repo)), installed(&agents(&repo)))
    );
    assert_eq!(
        fs::read_to_string(claude(&repo)).expect("the skill"),
        skill_text()
    );
    let before = fs::metadata(agents(&repo)).expect("the skill").mtime_nsec();
    let ran = skill(&repo, &["skill"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    let unchanged = |path: &Path| {
        format!(
            "The skill at {} is already the skill of ikarita 0.1.0.\n",
            path.display()
        )
    };
    assert_eq!(
        with_spec_version(&ran.stdout),
        format!("{}{}", unchanged(&claude(&repo)), unchanged(&agents(&repo)))
    );
    assert_eq!(
        fs::metadata(agents(&repo)).expect("the skill").mtime_nsec(),
        before
    );
    let ran = skill(&repo, &["skill", "--json"]);
    let targets = &json(&ran)["skill"]["targets"];
    assert_eq!(targets[1]["result"], "unchanged");
    assert_eq!(targets[1]["before"], env!("CARGO_PKG_VERSION"));
    assert_eq!(targets[1]["path"], agents(&repo).to_str().expect("UTF-8"));
}

#[test]
fn a_file_of_another_version_is_updated() {
    let repo = TestRepo::new();
    put(&agents(&repo), &text_of_version("0.0.9"));
    let ran = skill(&repo, &["skill", "--json"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    let version = env!("CARGO_PKG_VERSION");
    let path = agents(&repo).display().to_string();
    let path = serde_json::to_string(&path).expect("a string");
    assert_eq!(
        ran.stdout,
        format!(
            "{{\n  \"skill\": {{\n    \"version\": \"{version}\",\n    \"text\": null,\n    \"targets\": [\n      {{\n        \"path\": {path},\n        \"result\": \"updated\",\n        \"before\": \"0.0.9\",\n        \"message\": null\n      }}\n    ],\n    \"warnings\": []\n  }}\n}}\n"
        )
    );
    assert_eq!(
        fs::read_to_string(agents(&repo)).expect("the skill"),
        skill_text()
    );
    // A newer installed version is also replaced: the skill must match
    // the tool that the agent runs.
    put(&agents(&repo), &text_of_version("9.0.0"));
    let ran = skill(&repo, &["skill"]);
    assert_eq!(
        with_spec_version(&ran.stdout),
        format!(
            "Updated the skill at {} from ikarita 9.0.0 to 0.1.0.\n",
            agents(&repo).display()
        )
    );
}

#[test]
fn a_foreign_file_is_refused_and_the_other_target_is_installed() {
    let repo = TestRepo::new();
    fs::create_dir(home(&repo).join(".claude")).expect("the folder");
    let foreign = "---\nname: ikarita\ndescription: my own\n---\n\nMine.\n";
    put(&claude(&repo), foreign);
    let ran = skill(&repo, &["skill"]);
    assert_eq!(ran.code, Some(2));
    let message = format!(
        "did not write {}: a different SKILL.md is there. Move it, or install with --dir <folder>.",
        claude(&repo).display()
    );
    assert_eq!(ran.stderr, format!("ikarita: {message}\n"));
    assert_eq!(with_spec_version(&ran.stdout), installed(&agents(&repo)));
    assert_eq!(
        fs::read_to_string(claude(&repo)).expect("the file"),
        foreign
    );
    let ran = skill(&repo, &["skill", "--json"]);
    assert_eq!(ran.code, Some(2));
    assert_eq!(ran.stderr, format!("ikarita: {message}\n"));
    let document = json(&ran);
    let targets = &document["skill"]["targets"];
    assert_eq!(targets[0]["result"], "refused");
    assert_eq!(targets[0]["before"], Value::Null);
    assert_eq!(targets[0]["message"], message);
    assert_eq!(targets[1]["result"], "unchanged");
    assert_eq!(targets[1]["message"], Value::Null);
    assert_eq!(document["skill"]["warnings"], Value::Array(Vec::new()));
}

#[test]
fn a_link_or_a_folder_at_skill_md_is_refused() {
    let repo = TestRepo::new();
    let own = home(&repo).join("own.md");
    put(&own, &skill_text());
    fs::create_dir_all(agents(&repo).parent().expect("a folder")).expect("the folders");
    symlink(&own, agents(&repo)).expect("a link");
    let ran = skill(&repo, &["skill"]);
    assert_eq!(ran.code, Some(2));
    let message = format!(
        "did not write {}: it is not a regular file.",
        agents(&repo).display()
    );
    assert_eq!(ran.stderr, format!("ikarita: {message}\n"));
    assert_eq!(ran.stdout, "");
    assert!(
        fs::symlink_metadata(agents(&repo))
            .expect("the link")
            .is_symlink()
    );
    let ran = skill(&repo, &["skill", "--json"]);
    assert_eq!(json(&ran)["skill"]["targets"][0]["message"], message);
    fs::remove_file(agents(&repo)).expect("the link");
    fs::create_dir(agents(&repo)).expect("a folder");
    assert_eq!(
        skill(&repo, &["skill"]).stderr,
        format!("ikarita: {message}\n")
    );
}

#[test]
fn dir_writes_only_its_target() {
    let repo = TestRepo::new();
    let target = repo.folder().join("tmp/tools/skills/ikarita/SKILL.md");
    for args in [
        &["skill", "--dir", "tools/skills"][..],
        &["skill", "--dir=./tools/skills/"],
    ] {
        let ran = skill(&repo, args);
        assert_eq!(ran.code, Some(0), "{}", ran.stderr);
        assert!(
            ran.stdout.contains(&format!(" {}", target.display())),
            "{}",
            ran.stdout
        );
    }
    assert_eq!(
        fs::read_to_string(&target).expect("the skill"),
        skill_text()
    );
    assert!(fs::read_dir(home(&repo)).expect("home").next().is_none());
    // --dir needs no HOME.
    let output = repo
        .command(&["skill", "--dir", "tools/skills"])
        .current_dir(repo.folder().join("tmp"))
        .env_remove("HOME")
        .output()
        .expect("the binary runs");
    assert_eq!(ran_of(output).code, Some(0));
}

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
