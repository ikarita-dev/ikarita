//! `comment --on` (37b): the CI job file, and the script of its job that
//! reads, as GitHub runs it. `comment_post.rs` has the job that writes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use yaml_rust2::{Yaml, YamlLoader};

use super::harness::{BINARY, Ran, TestRepo, ran};

const FILE: &str = ".github/workflows/ikarita-comment.yml";
pub const MARK: &str = "<!-- ikarita: this comment is updated at each push -->";

pub fn library() -> TestRepo {
    let repo = TestRepo::with_example("rust-request-library");
    let ran = repo.run(&["comment", "--on"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    repo
}

fn yaml(repo: &TestRepo) -> Yaml {
    let mut all = YamlLoader::load_from_str(&repo.read(FILE)).expect("YAML");
    all.remove(0)
}

/// The script of the last step of a job that has one.
pub fn script(repo: &TestRepo, job: &str) -> String {
    let yaml = yaml(repo);
    let steps = yaml["jobs"][job]["steps"].as_vec().expect("the steps");
    let step = steps.iter().rfind(|step| step["run"].as_str().is_some());
    let step = step.expect("a script");
    assert_eq!(step["shell"].as_str(), Some("bash"));
    step["run"].as_str().expect("a script").to_owned()
}

/// Runs a script as `shell: bash` of GitHub does, with only these variables.
pub fn bash(folder: &Path, script: &str, env: &[(&str, &str)]) -> Ran {
    let file = folder.join("script.sh");
    fs::write(&file, script).expect("the script");
    let own = PathBuf::from(BINARY);
    let own = own.parent().expect("a folder").display();
    let path = std::env::var("PATH").unwrap_or_default();
    let mut command = Command::new("bash");
    command
        .args(["--noprofile", "--norc", "-eo", "pipefail"])
        .arg(&file)
        .env_clear()
        .env("PATH", format!("{own}:{path}"))
        .env("RUNNER_TEMP", folder)
        .env("GITHUB_STEP_SUMMARY", folder.join("summary.md"))
        .envs(env.iter().copied());
    ran(command.output().expect("bash runs"))
}

/// The folder of a job of the runner.
pub fn runner(repo: &TestRepo, name: &str) -> PathBuf {
    let folder = repo.folder().join("tmp").join(name);
    fs::create_dir_all(&folder).expect("a folder");
    folder
}

#[test]
fn the_file_is_written_one_time_and_never_over_another_one() {
    let repo = library();
    let written = repo.read(FILE);
    let ran = repo.run(&["comment", "--on"]);
    assert!(ran.stdout.starts_with("The comment is on already: "));
    let changed = written.replace("ubuntu-latest", "ubuntu-24.04");
    repo.write(FILE, &changed);
    let ran = repo.run(&["comment", "--on"]);
    assert_eq!((ran.code, &*ran.stdout), (Some(2), ""));
    assert!(ran.stderr.contains("does not write over it"));
    assert_eq!(repo.read(FILE), changed);
    let ran = repo.run(&["comment", "--on", "--short"]);
    assert!(ran.stderr.contains("--on cannot go with --short"));
}

#[test]
fn a_build_from_source_writes_no_file() {
    let repo = TestRepo::with_example("rust-request-library");
    let source = [("IKARITA_TEST_RELEASE_BUILD", &"".into())];
    let ran = repo.run_with(&["comment", "--on"], &source);
    assert_eq!(ran.code, Some(2));
    assert!(ran.stderr.contains("is not a release"));
    assert!(!repo.root.join(FILE).exists());
}

#[test]
fn only_the_job_with_no_code_can_write() {
    let repo = library();
    let yaml = yaml(&repo);
    let on = yaml["on"].as_hash().expect("the events");
    let on: Vec<_> = on.keys().filter_map(Yaml::as_str).collect();
    assert_eq!(on, ["pull_request"]);
    assert!(yaml["permissions"].as_hash().expect("none").is_empty());
    let rights = |job: &str| {
        let own = yaml["jobs"][job]["permissions"].as_hash().expect("rights");
        let own = own
            .iter()
            .filter_map(|(k, v)| Some((k.as_str()?, v.as_str()?)));
        own.map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>()
    };
    assert_eq!(yaml["jobs"].as_hash().expect("the jobs").len(), 2);
    assert_eq!(rights("read"), ["contents: read"]);
    assert_eq!(rights("post"), ["pull-requests: write"]);
    let condition = yaml["jobs"]["post"]["if"].as_str().expect("a condition");
    assert!(condition.contains("!cancelled() && github.event_name == 'pull_request' && "));
    assert!(condition.contains("head.repo.full_name == github.repository"));

    let mut with_token = 0;
    let mut order = Vec::new();
    for job in ["read", "post"] {
        for step in yaml["jobs"][job]["steps"].as_vec().expect("the steps") {
            // No value of GitHub is in a line of the shell.
            assert!(!step["run"].as_str().unwrap_or_default().contains("${{"));
            if let Some(uses) = step["uses"].as_str() {
                let (name, commit) = uses.split_once('@').expect("a commit");
                assert!(name.starts_with("actions/"), "{uses}");
                assert!(commit.len() == 40, "{uses}");
                assert!(job == "read" || name == "actions/download-artifact");
                order.push(name.to_owned());
            }
            if step["run"]
                .as_str()
                .is_some_and(|run| run.starts_with("cargo install"))
            {
                order.push("install".to_owned());
            }
            let has = |own: &Yaml| {
                let own = own.as_hash().into_iter().flatten();
                own.filter_map(|(_, value)| value.as_str())
                    .any(|value| value.contains("token") || value.contains("secrets"))
            };
            with_token += usize::from(has(&step["env"]) || has(&step["with"]));
        }
    }
    assert_eq!(with_token, 1);
    let at = |name: &str| order.iter().position(|own| own == name).expect("the step");
    assert!(at("install") < at("actions/checkout"));
    let steps = yaml["jobs"]["read"]["steps"].as_vec().expect("the steps");
    let checkout = steps.iter().find(|step| {
        let uses = step["uses"].as_str().unwrap_or_default();
        uses.starts_with("actions/checkout@")
    });
    let with = &checkout.expect("the checkout")["with"];
    assert_eq!(with["persist-credentials"].as_bool(), Some(false));
}

#[test]
fn the_job_that_reads_gives_the_text_and_never_prints_it() {
    let repo = library();
    repo.commit_all();
    let script = script(&repo, "read");
    let mut runs = 0;
    let mut run = |repo: &TestRepo| {
        runs += 1;
        let folder = runner(repo, &format!("read{runs}"));
        let line = format!("cd '{}'\n{script}", repo.root.display());
        let ran = bash(&folder, &line, &[]);
        assert_eq!((ran.code, &*ran.stdout, &*ran.stderr), (Some(0), "", ""));
        let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap_or_default();
        (
            read("comment/state"),
            read("comment/text.md"),
            read("summary.md"),
        )
    };
    let clock = repo.read("src/clock.rs").replace("\"today\"", "\"now\"");
    repo.write("src/clock.rs", &clock);
    repo.commit_all();
    let (state, text, summary) = run(&repo);
    assert_eq!(state, "text\n");
    assert!(
        text.starts_with(&format!("{MARK}\n**1 part changed. ")),
        "{text}"
    );
    assert_eq!(summary, text);

    repo.write("NOTES.md", "# Notes\n");
    repo.commit_all();
    let nothing = (
        String::from("nothing\n"),
        String::new(),
        "No part of the app changed.\n".into(),
    );
    assert_eq!(run(&repo), nothing);

    // An error has the text of git: it is code in the summary.
    fs::remove_file(repo.root.join(".git/HEAD")).expect("the file");
    let (state, _, summary) = run(&repo);
    assert_eq!(state, "failed\n");
    assert!(summary.starts_with("ikarita could not read this change:\n\n    ikarita: "));
}
