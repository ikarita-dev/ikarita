//! The state of the description template (23a, D346, D354, D355, D358):
//! before a template, `map`, the hook and `check` only count the parts and
//! name `ikarita template`, and nothing fails; the block of `AGENTS.md`
//! follows the state; the command `template` writes and reads
//! `ikarita.toml`.

use serde_json::Value;

use super::descriptions::{add_bare_module, check};
use super::support::{Fresh, line_with};

/// The variable empty: the block is on (the harness turns it off).
const ON: (&str, &str) = ("IKARITA_NO_AGENTS", "");

#[test]
fn before_a_template_the_hook_map_and_check_only_count() {
    let fresh = Fresh::new();
    add_bare_module(&fresh, "alpha");
    let ran = fresh.tool(&["map"]);
    assert!(!ran.stderr.contains("no description"), "{}", ran.stderr);
    assert!(
        ran.stdout.contains(
            "1 of 3 parts has no description. To let agents write it, run: ikarita template\n"
        ),
        "{}",
        ran.stdout
    );
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "alpha"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let line = line_with(&ran.stderr, "changed part");
    assert_eq!(
        line,
        "ikarita: 1 changed part has no description. To let agents write it, run: ikarita template"
    );
    assert!(line.len() < 100);
    assert!(
        !ran.stderr.contains("ikarita: no description:"),
        "{}",
        ran.stderr
    );
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.stdout.ends_with(
            "warning: 1 changed part has no description. To let agents write it, run: ikarita template\n"
        ),
        "{}",
        ran.stdout
    );
    let ran = fresh.tool(&["check", "--base", "HEAD~1", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["check"]["descriptions"]["template"], Value::Null);
    assert_eq!(
        document["check"]["descriptions"]["missing"][0]["path"],
        "src/alpha.rs"
    );
}

#[test]
fn each_count_line_says_has_for_one_part_and_have_for_two() {
    // Before a template: `map`, the hook and `check`.
    let fresh = Fresh::new();
    add_bare_module(&fresh, "alpha");
    add_bare_module(&fresh, "beta");
    let ran = fresh.tool(&["map"]);
    assert!(
        ran.stdout.contains(
            "2 of 4 parts have no description. To let agents write them, run: ikarita template\n"
        ),
        "{}",
        ran.stdout
    );
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "two"]);
    assert_eq!(
        line_with(&ran.stderr, "changed part"),
        "ikarita: 2 changed parts have no description. To let agents write them, run: ikarita template"
    );
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert!(
        ran.stdout.ends_with(
            "warning: 2 changed parts have no description. To let agents write them, run: ikarita template\n"
        ),
        "{}",
        ran.stdout
    );
    // After a template: the count line of `map`, for 1 and for 2.
    let fresh = Fresh::with_template();
    add_bare_module(&fresh, "alpha");
    let ran = fresh.tool(&["map"]);
    assert!(
        ran.stdout
            .contains("1 of 3 parts has no description in the code.\n"),
        "{}",
        ran.stdout
    );
    add_bare_module(&fresh, "beta");
    let ran = fresh.tool(&["map"]);
    assert!(
        ran.stdout
            .contains("2 of 4 parts have no description in the code.\n"),
        "{}",
        ran.stdout
    );
}

#[test]
fn after_a_template_the_variable_warn_still_makes_it_a_warning() {
    let fresh = Fresh::with_template();
    add_bare_module(&fresh, "alpha");
    fresh.commit("alpha");
    assert_eq!(check(&fresh.repo, "HEAD~1", &[]).code, Some(1));
    let ran = check(&fresh.repo, "HEAD~1", &[("IKARITA_DESCRIPTIONS", "warn")]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.stdout
            .contains("warning: no description: src/alpha.rs.")
    );
}

#[test]
fn the_block_of_agents_follows_the_state_of_the_template() {
    let fresh = Fresh::new();
    assert_eq!(fresh.tool_in(fresh.root(), &["map"], &[ON]).code, Some(0));
    let agents = fresh.repo.read("AGENTS.md");
    assert!(agents.contains("Do not add description comments that nobody asked for"));
    assert!(agents.contains("tell them to run `ikarita template`"));
    let ran = fresh.tool(&["template", "doc"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    // The command writes only ikarita.toml; the next map writes the block.
    assert_eq!(fresh.repo.read("AGENTS.md"), agents);
    let ran = fresh.tool_in(fresh.root(), &["map"], &[ON]);
    assert!(
        ran.stderr
            .contains("wrote the block of ikarita in AGENTS.md"),
        "{}",
        ran.stderr
    );
    let agents = fresh.repo.read("AGENTS.md");
    assert!(
        agents.contains("in the\n   template of `ikarita.toml`"),
        "{agents}"
    );
    // The hook writes it again when the template goes.
    fresh.commit("template");
    fresh.git(&["rm", "-q", "ikarita.toml"]);
    let mut command = fresh.git_command(fresh.root(), &["commit", "-q", "-m", "no template"]);
    command.env(ON.0, ON.1);
    let ran = crate::harness::ran(command.output().expect("git runs"));
    assert!(
        ran.stderr
            .contains("wrote the block of ikarita in AGENTS.md"),
        "{}",
        ran.stderr
    );
    let committed = fresh.git(&["show", "HEAD:AGENTS.md"]);
    assert!(
        committed.contains("Do not add description comments"),
        "{committed}"
    );
}

#[test]
fn the_command_template_writes_and_reads_the_settings_file() {
    let fresh = Fresh::new();
    let ran = fresh.tool(&["template"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.stdout,
        "No description template yet. A person chooses it with: ikarita template\n"
    );
    let ran = fresh.tool(&["template", "doc"]);
    assert_eq!(
        ran.stdout,
        "Saved the description template Doc comment in ikarita.toml. Commit it with your next change.\n"
    );
    assert_eq!(
        fresh.repo.read("ikarita.toml"),
        "# Settings of ikarita for this repository.\n[descriptions]\ntemplate = \"doc\"\n"
    );
    let ran = fresh.tool(&["template", "doc", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["template"]["template"], "doc");
    assert_eq!(document["template"]["file"], "ikarita.toml");
    assert_eq!(document["template"]["changed"], false);
    let ran = fresh.tool(&[
        "template",
        "custom",
        "--text",
        "// Team: web\n// {description}",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        fresh
            .repo
            .read("ikarita.toml")
            .contains("custom = '''\n// Team: web\n// {description}\n'''\n")
    );
    let ran = fresh.tool(&["template"]);
    assert_eq!(ran.stdout, "Description template: Custom (ikarita.toml).\n");
    let ran = fresh.tool(&["template", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["template"]["template"], "custom");
    assert_eq!(document["template"]["warnings"], serde_json::json!([]));
    // Each result has `warnings` (10a): here the note of a key that this
    // version does not know.
    let text = fresh.repo.read("ikarita.toml");
    fresh
        .repo
        .write("ikarita.toml", &format!("{text}later = 1\n"));
    let ran = fresh.tool(&["template", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(
        document["template"]["warnings"][0]["code"], "settings-key-unknown",
        "{document}"
    );
    let ran = fresh.tool(&["template", "custom", "--text", "// no place"]);
    assert_eq!(ran.code, Some(2));
    assert_eq!(
        ran.stderr,
        "ikarita: the text of --text is not a custom template: Write {description} exactly one time. Run \"ikarita template --help\".\n"
    );
}

#[test]
fn a_bad_settings_file_stops_map_and_check() {
    let fresh = Fresh::new();
    fresh
        .repo
        .write("ikarita.toml", "[descriptions]\ntemplate = \"jsdoc\"\n");
    let before = fresh.repo.read("docs/ikarita/README.md");
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(2), "{ran:?}");
    assert!(
        ran.stderr.starts_with(
            "ikarita: ikarita.toml:2: template must be doc, plain, custom or file, not 'jsdoc'."
        ),
        "{}",
        ran.stderr
    );
    assert_eq!(fresh.repo.read("docs/ikarita/README.md"), before);
    assert_eq!(fresh.tool(&["check"]).code, Some(2));
    fresh.repo.write(
        "ikarita.toml",
        "[descriptions]\ntemplate = \"doc\"\nwidth = 80\n",
    );
    let ran = fresh.tool(&["check"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.stderr.contains("settings-key-unknown")
            || ran
                .stderr
                .contains("does not know the key 'descriptions.width'"),
        "{}",
        ran.stderr
    );
}

#[test]
fn a_custom_template_is_removed_from_the_description() {
    // D353: the box shows only the text at the place of {description}.
    let repo = crate::harness::TestRepo::with_example("js-one-package");
    repo.write(
        "ikarita.toml",
        "[descriptions]\ntemplate = \"custom\"\ncustom = '''\n/**\n * Summary: {description}\n * Team: web\n */\n'''\n",
    );
    let main = repo.read("src/main.tsx");
    repo.write(
        "src/main.tsx",
        &format!("/**\n * Summary: Starts the shop.\n * Team: web\n */\n\n{main}"),
    );
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let parts = document["map"]["data"]["parts"].as_array().expect("parts");
    let main = parts
        .iter()
        .find(|part| part["code"]["path"] == "src/main.tsx")
        .expect("main.tsx");
    assert_eq!(main["description"]["summary"], "Starts the shop.", "{main}");
}
