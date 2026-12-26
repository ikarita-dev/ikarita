//! `comment --on` (37b): the CI job file, and its two scripts as GitHub runs
//! them, with a stand-in for the API of GitHub.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use yaml_rust2::{Yaml, YamlLoader};

use super::github::{GitHub, HEAD, TOKEN};
use super::harness::{BINARY, Ran, TestRepo, ran};

const FILE: &str = ".github/workflows/ikarita-comment.yml";
const MARK: &str = "<!-- ikarita: this comment is updated at each push -->";
const BOT: (&str, &str) = ("github-actions[bot]", "Bot");

fn library() -> TestRepo {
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
fn script(repo: &TestRepo, job: &str) -> String {
    let yaml = yaml(repo);
    let steps = yaml["jobs"][job]["steps"].as_vec().expect("the steps");
    let step = steps.iter().rfind(|step| step["run"].as_str().is_some());
    let step = step.expect("a script");
    assert_eq!(step["shell"].as_str(), Some("bash"));
    step["run"].as_str().expect("a script").to_owned()
}

/// Runs a script as `shell: bash` of GitHub does, with only these variables.
fn bash(folder: &Path, script: &str, env: &[(&str, &str)]) -> Ran {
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
fn runner(repo: &TestRepo, name: &str) -> PathBuf {
    let folder = repo.folder().join("tmp").join(name);
    fs::create_dir_all(&folder).expect("a folder");
    folder
}

/// What the job that writes did.
struct Posted {
    log: String,
    summary: String,
}

/// Runs the job that writes, with what the job that reads gave it.
fn post(github: &GitHub, state: &str, text: &str) -> Posted {
    let repo = library();
    let folder = runner(&repo, "post");
    fs::create_dir_all(folder.join("comment")).expect("a folder");
    fs::write(folder.join("comment/state"), format!("{state}\n")).expect("the state");
    fs::write(folder.join("comment/text.md"), text).expect("the text");
    let env = [
        ("GH_TOKEN", TOKEN),
        ("NUMBER", "7"),
        ("HEAD", HEAD),
        ("GITHUB_API_URL", &github.origin),
        ("GITHUB_REPOSITORY", "a/shop"),
    ];
    let ran = bash(&folder, &script(&repo, "post"), &env);
    assert_eq!(ran.code, Some(0), "{} {}", ran.stdout, ran.stderr);
    let summary = fs::read_to_string(folder.join("summary.md")).unwrap_or_default();
    for said in [&ran.stdout, &ran.stderr, &summary] {
        assert!(!said.contains(TOKEN), "{said}");
    }
    Posted {
        log: ran.stdout + &ran.stderr,
        summary,
    }
}

fn text(words: &str) -> String {
    format!("{MARK}\n**{words}**\n")
}

fn old() -> String {
    text("old facts")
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

#[test]
fn the_first_run_writes_one_comment_and_the_next_one_updates_it() {
    let github = GitHub::with(&[("a-person", "User", "Looks good.")]);
    let first = text("1 part changed. `$(id)` \"q\" \\ é");
    post(&github, "text", &first);
    assert_eq!(github.comments()[1..], [(2, first)]);
    // The run that made it can be deleted: the job looks only at the comment.
    let next = text("2 parts changed.");
    post(&github, "text", &next);
    assert_eq!(github.comments()[1..], [(2, next)]);
    assert_eq!(github.comments()[0].1, "Looks good.");
}

#[test]
fn of_two_own_comments_one_stays() {
    let old = old();
    let github = GitHub::with(&[
        (BOT.0, BOT.1, &old),
        (BOT.0, BOT.1, &old),
        (BOT.0, BOT.1, &old),
    ]);
    let new = text("new facts");
    post(&github, "text", &new);
    assert_eq!(github.comments(), [(1, new)]);
}

#[test]
fn a_comment_of_another_account_or_with_another_start_stays() {
    let old = old();
    let quoted = format!("> {old}");
    let others = [
        ("a-person", "User", &*old),
        // An app of a stranger, and a name that looks the same.
        ("other-app[bot]", "Bot", &old),
        ("github-actions", "User", &old),
        // Another job of this repository.
        (BOT.0, BOT.1, "Coverage: 80 %"),
        (BOT.0, BOT.1, &quoted),
    ];
    let github = GitHub::with(&others);
    let before = github.comments();
    let new = text("new facts");
    post(&github, "text", &new);
    assert_eq!(github.comments()[..5], before);
    assert_eq!(github.comments()[5..], [(6, new)]);
    assert_eq!(github.writes(), ["POST /repos/a/shop/issues/7/comments"]);
}

#[test]
fn the_comment_is_found_after_many_others() {
    let old = old();
    let mut all = vec![("a-person", "User", "hello"); 230];
    all.push((BOT.0, BOT.1, &old));
    let github = GitHub::with(&all);
    post(&github, "text", &text("new facts"));
    assert_eq!(github.writes(), ["PATCH /repos/a/shop/issues/comments/231"]);
}

#[test]
fn a_push_with_nothing_to_say_takes_the_old_facts_away() {
    for (state, words) in [
        ("nothing", "**No part of the app changed.**"),
        ("failed", "**ikarita could not read this change: "),
        // The first job reached its time limit: there is no state.
        ("", "**ikarita could not read this change: "),
    ] {
        let github = GitHub::with(&[]);
        post(&github, state, "");
        assert_eq!(github.writes(), [""; 0]);
        let github = GitHub::with(&[(BOT.0, BOT.1, &old())]);
        // The text of a run that failed can be a part of one.
        post(&github, state, "half");
        let said = &github.comments()[0].1;
        assert!(said.starts_with(&format!("{MARK}\n{words}")), "{said}");
        assert!(
            said.ends_with("<sub>ikarita, at 1111111.</sub>\n"),
            "{said}"
        );
    }
}

#[test]
fn a_newer_push_keeps_its_own_comment() {
    let github = GitHub::with(&[(BOT.0, BOT.1, &old())]);
    github.change(|state| state.head = "7".repeat(40));
    let posted = post(&github, "text", &text("facts of an older push"));
    assert!(posted.log.contains("has a newer commit"));
    assert_eq!(github.writes(), [""; 0]);
}

#[test]
fn an_error_of_the_api_is_a_warning_with_its_reason() {
    for (method, status, words) in [
        ("GET", 404, "GitHub answered 404 to GET"),
        ("POST", 403, "does not let this job write a comment (403)"),
        ("POST", 502, "GitHub answered 502 to POST"),
    ] {
        let github = GitHub::with(&[]);
        github.change(|state| state.errors = vec![(method, status, 1)]);
        let posted = post(&github, "text", &text("facts"));
        assert!(posted.log.starts_with("::warning::"), "{}", posted.log);
        assert!(posted.summary.contains(words), "{}", posted.summary);
        // A second POST could make a second comment.
        assert!(github.comments().is_empty());
        assert!(github.writes().len() < 2);
    }
    // Only one bad moment: the job asks again.
    let github = GitHub::with(&[(BOT.0, BOT.1, &old())]);
    github.change(|state| state.errors = vec![("GET", 503, 1), ("PATCH", 502, 1)]);
    let new = text("new facts");
    post(&github, "text", &new);
    assert_eq!(github.comments(), [(1, new)]);
}

#[test]
fn no_answer_of_the_api_is_a_warning() {
    let mut github = GitHub::with(&[]);
    // Nothing listens on this port.
    github.origin = "http://127.0.0.1:1".to_owned();
    let posted = post(&github, "text", &text("facts"));
    assert!(posted.summary.contains("GitHub answered 000 to GET"));
}

#[test]
fn a_text_over_the_limit_of_github_is_only_in_the_summary() {
    let github = GitHub::with(&[(BOT.0, BOT.1, &old())]);
    let most = text(&"é".repeat(65_536 - text("").chars().count()));
    post(&github, "text", &most);
    // Compared with no print of the long text.
    assert!(github.comments() == [(1, most.clone())]);
    post(&github, "text", &format!("{most}é"));
    let said = &github.comments()[0].1;
    assert!(
        said.contains("**The text is too long for a comment: "),
        "{said}"
    );
}

#[test]
fn a_text_that_the_job_could_not_find_again_is_not_written() {
    let github = GitHub::with(&[]);
    let posted = post(&github, "text", "@everyone\n");
    assert!(posted.summary.contains("does not start with the mark"));
    assert_eq!(github.writes(), [""; 0]);
}
