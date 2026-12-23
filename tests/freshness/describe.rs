//! The command `describe` (29b, D521): the part by its path and its name, the text and its writer, the same text again, each option, and each error.

use std::io::Write as _;
use std::process::Stdio;

use serde_json::Value;

use super::descriptions::add_bare_module;
use super::support::{Fresh, line_with};
use crate::harness::{Ran, ran};

pub const FILE: &str = "docs/ikarita/descriptions/crate/shop-notes.toml";
pub const BY: &str = "--by=tool/model-1";

/// A repository with a module `alpha` with no description, committed.
pub fn with_alpha() -> Fresh {
    let fresh = Fresh::new();
    fresh
        .repo
        .write("ikarita.toml", "[descriptions]\nrequired = true\n");
    add_bare_module(&fresh, "alpha");
    fresh.commit("alpha");
    fresh
}

/// `describe` with the writer of the tests: it must succeed.
pub fn describe(fresh: &Fresh, part: &str, text: &str) -> Ran {
    let ran = fresh.tool(&["describe", part, text, BY]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran
}

fn json(ran: &Ran) -> Value {
    let value: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    value["describe"].clone()
}

#[test]
fn a_text_goes_into_the_file_of_the_app_and_no_code_file_changes() {
    let fresh = with_alpha();
    let done = describe(&fresh, "src/alpha.rs", "Counts the notes. It is fast.");
    assert_eq!(
        done.stdout,
        format!("ikarita: wrote the description of alpha in {FILE}. Commit it with your change.\n")
    );
    let text = fresh.repo.read(FILE);
    let hash = text
        .split("code = \"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("a hash")
        .to_owned();
    let head = fresh.rev("HEAD");
    assert_eq!(
        text,
        format!(
            "# The descriptions of the parts of shop-notes. Write them with: ikarita describe\n\n[\"module:shop-notes::alpha\"]\ntext = \"Counts the notes. It is fast.\"\nby = \"tool/model-1\"\nat = 2026-01-01T00:00:00+00:00\ncommit = \"{head}\"\ncode = \"{hash}\"\n"
        )
    );
    assert_eq!(fresh.status(), format!("?? {FILE}\n"));
    // The same text for the same code: no write.
    let again = describe(
        &fresh,
        "module:shop-notes::alpha",
        "Counts the notes. It is fast.",
    );
    assert_eq!(
        again.stdout,
        "ikarita: the description of alpha is already this text.\n"
    );
    // The same text for a new code records the new hash.
    fresh.repo.write("src/alpha.rs", "pub fn y() {}\n");
    let stale = fresh.tool(&["describe", "--stale"]);
    assert_eq!(stale.code, Some(0));
    assert_eq!(
        stale.stdout,
        format!(
            "module:shop-notes::alpha  {FILE}  2026-01-01  tool/model-1\nikarita: the code of 1 description changed after the text. This is only information.\n"
        )
    );
    describe(&fresh, "src/alpha.rs", "Counts the notes. It is fast.");
    assert_ne!(fresh.repo.read(FILE), text);
    let stale = fresh.tool(&["describe", "--stale", "--json"]);
    assert_eq!(json(&stale)["stale"], serde_json::json!([]));
    // An unknown key of the entry stays.
    let more = format!("{}later = [1, 2]\n", fresh.repo.read(FILE));
    fresh.repo.write(FILE, &more);
    let done = describe(&fresh, "src/alpha.rs", "Another text.");
    line_with(&done.stderr, "does not know the key 'later'");
    assert!(fresh.repo.read(FILE).ends_with("later = [1, 2]\n"));
}

#[test]
fn the_text_of_standard_input_and_the_writer_in_a_terminal() {
    let fresh = with_alpha();
    let mut command = fresh.program(
        "ikarita",
        fresh.root(),
        &["describe", "src/alpha.rs", "-", BY],
    );
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the tool");
    child
        .stdin
        .take()
        .expect("a pipe")
        .write_all(b"First line.  \r\n\r\n<b>More</b> [x]\n")
        .expect("a write");
    let done = ran(child.wait_with_output().expect("the tool"));
    assert_eq!(done.code, Some(0), "{done:?}");
    assert!(
        fresh
            .repo
            .read(FILE)
            .contains("text = \"\"\"\nFirst line.\n\n<b>More</b> [x]\"\"\"\n")
    );
    // With no terminal, the writer must name itself.
    let no = fresh.tool(&["describe", "src/alpha.rs", "A text."]);
    assert_eq!(no.code, Some(2));
    line_with(&no.stderr, "Add --by <tool>/<model>");
    // In a terminal, the writer is the person of git; an e-mail address
    // never goes into the file.
    let terminal = [("IKARITA_TEST_TERMINAL", "1")];
    let alpha = fresh.repo.read("src/alpha.rs");
    for (name, by, words) in [
        ("Ada L", "human:Ada L", "Ada L"),
        ("ada@example.com", "human", "a person"),
    ] {
        fresh.git(&["config", "user.name", name]);
        let args = ["describe", "src/alpha.rs", name];
        let done = fresh.tool_in(fresh.root(), &args, &terminal);
        assert_eq!(done.code, Some(0), "{done:?}");
        let text = fresh.repo.read(FILE);
        assert!(text.contains(&format!("by = \"{by}\"\n")), "{text}");
        // The list shows the words for a reader; the JSON has the form of
        // the file.
        fresh
            .repo
            .write("src/alpha.rs", &format!("{alpha}\nfn new() {{}}\n"));
        let list = fresh.tool(&["describe", "--stale"]).stdout;
        assert!(list.contains(&format!("  {words}\n")), "{list}");
        assert!(!list.contains("human"), "{list}");
        let list = json(&fresh.tool(&["describe", "--stale", "--json"]));
        assert_eq!(list["stale"][0]["by"], by);
        fresh.repo.write("src/alpha.rs", &alpha);
    }
}

#[test]
fn each_error_has_its_code_and_writes_nothing() {
    let fresh = with_alpha();
    let long = "a".repeat(2_001);
    for (args, code) in [
        (
            vec!["describe", "src/none.rs", "A.", BY],
            "describe-unknown-part",
        ),
        (vec!["describe", "../x", "A.", BY], "describe-unknown-part"),
        (
            vec!["describe", "src/alpha.rs", " ", BY],
            "describe-bad-text",
        ),
        (
            vec!["describe", "src/alpha.rs", "\u{1b}[31mA.", BY],
            "describe-bad-text",
        ),
        (
            vec!["describe", "src/alpha.rs", &long, BY],
            "describe-bad-text",
        ),
        (
            vec!["describe", "src/alpha.rs", "A."],
            "describe-by-missing",
        ),
        (
            vec!["describe", "src/alpha.rs", "A.", "--by=a\nb"],
            "describe-bad-by",
        ),
        (vec!["describe", "src/alpha.rs"], "usage"),
        (vec!["describe"], "usage"),
        (vec!["describe", "a", "b", "c", BY], "usage"),
        (vec!["describe", "--stale", "a"], "usage"),
        (vec!["describe", "--import", "--prune"], "usage"),
    ] {
        let mut args = args;
        args.push("--json");
        let done = fresh.tool(&args);
        assert_eq!(done.code, Some(2), "{args:?}: {done:?}");
        let value: Value = serde_json::from_str(&done.stdout).expect("JSON");
        assert_eq!(value["error"]["code"], code, "{args:?}: {value}");
    }
    assert_eq!(fresh.status(), "");
    // A bad file stops each command that reads it, with its line.
    fresh.repo.write(
        FILE,
        "# The descriptions of the parts of shop-notes\n[\"a\"]\nby = \"x\"\n",
    );
    for args in [
        &["map"][..],
        &["check"],
        &["open", "--out", "x.html"],
        &["describe", "--stale"],
    ] {
        let done = fresh.tool(args);
        assert_eq!(done.code, Some(2), "{args:?}: {done:?}");
        line_with(&done.stderr, &format!("{FILE}:2: the entry a has no text"));
    }
}

#[test]
fn remove_import_and_prune() {
    let fresh = with_alpha();
    // The dry run writes nothing.
    let dry = fresh.tool(&["describe", "--import", "--dry-run"]);
    assert!(
        dry.stdout
            .contains("\nNothing was written (--dry-run). ikarita: imported "),
        "{}",
        dry.stdout
    );
    assert_eq!(fresh.status(), "");
    let code = fresh.repo.read("src/lib.rs");
    let done = json(&fresh.tool(&["describe", "--import", "--json"]));
    assert_eq!(done["written"], true);
    let entries = done["entries"].as_array().expect("a list");
    assert!(entries.iter().all(|entry| entry["by"] == "unknown"));
    assert!(
        entries
            .iter()
            .all(|entry| entry["at"] == "2026-01-01T00:00:00Z")
    );
    assert!(!entries.is_empty());
    assert_eq!(fresh.repo.read("src/lib.rs"), code);
    assert_eq!(fresh.status(), format!("?? {FILE}\n"));
    let again = fresh.tool(&["describe", "--import"]);
    assert_eq!(
        again.stdout,
        "ikarita: there is no doc comment to import.\n"
    );
    // An entry of no part: `check` warns, `--prune` removes it.
    let text = fresh.repo.read(FILE);
    let wrong = "\n[\"module:shop-notes::wrong\"]\ntext = \"A slip.\"\n";
    fresh.repo.write(FILE, &format!("{text}{wrong}"));
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    assert!(fresh.repo.read(FILE).contains("::wrong"));
    let check = fresh.tool(&["check"]);
    assert_eq!(check.code, Some(0), "{check:?}");
    line_with(
        &check.stderr,
        "describes module:shop-notes::wrong, which is no part of the map. Run: ikarita describe --prune",
    );
    let done = fresh.tool(&["describe", "--prune"]);
    assert_eq!(done.code, Some(0));
    assert_eq!(fresh.repo.read(FILE), text);
    // The last entry goes with its file.
    for entry in entries {
        let part = entry["part"].as_str().expect("a name");
        assert_eq!(fresh.tool(&["describe", part, "--remove"]).code, Some(0));
    }
    assert!(!fresh.root().join("docs/ikarita/descriptions").exists());
    let none = fresh.tool(&["describe", "src/alpha.rs", "--remove"]);
    assert_eq!(
        none.stdout,
        "ikarita: alpha has no entry in a description file.\n"
    );
}
