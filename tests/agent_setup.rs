//! The install by an agent (30b): the runbook `setup.md` names only commands
//! that the program has, the guide shows the list of the runbook, and each
//! place to install shows the way with the agent first (D690 to D695).

// The test runs the program itself, as the other tests of the commands.
#![allow(clippy::disallowed_types)]

use std::path::Path;
use std::process::Command;

use ikarita_model::NAME;

fn source(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    std::fs::read_to_string(path)
        .expect(file)
        .replace("{{NAME_UPPER}}", &NAME.to_ascii_uppercase())
        .replace("{{NAME}}", NAME)
}

fn setup() -> String {
    source("share-service/site/setup.md")
}

fn help(arguments: &[&str]) -> String {
    let ran = Command::new(env!("CARGO_BIN_EXE_ikarita"))
        .args(arguments)
        .arg("--help")
        .output()
        .expect("the program runs");
    assert!(ran.status.success(), "{arguments:?}");
    String::from_utf8(ran.stdout).expect("UTF-8")
}

/// The pieces of code of a markdown text: each fenced block of `sh` line by
/// line, and each inline span.
fn code(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut fence: Option<bool> = None;
    for line in text.lines() {
        if let Some(language) = line.strip_prefix("```") {
            fence = match fence {
                None => Some(language == "sh"),
                Some(_) => None,
            };
        } else if fence == Some(true) {
            found.extend(
                line.split([';', '|', '&', '\'', '<'])
                    .map(|part| part.trim().to_owned()),
            );
        } else if fence.is_none() {
            found.extend(line.split('`').skip(1).step_by(2).map(str::to_owned));
        }
    }
    found
}

#[test]
fn each_command_of_the_runbook_is_in_the_help_of_the_program() {
    let tool = help(&[]);
    let mut commands = Vec::new();
    for piece in code(&setup()) {
        let piece = piece.strip_prefix("~/.local/bin/").unwrap_or(&piece);
        let Some(arguments) = piece.strip_prefix(&format!("{NAME} ")) else {
            continue;
        };
        let mut words = arguments.split_whitespace();
        let first = words.next().expect("a word");
        let (text, options): (_, Vec<&str>) = if first.starts_with("--") {
            (tool.clone(), vec![first])
        } else if first.starts_with(|letter: char| letter.is_ascii_digit()) || first.contains('{') {
            // The text that `--version` prints.
            continue;
        } else {
            commands.push(first.to_owned());
            (
                help(&[first]),
                words.filter(|word| word.starts_with("--")).collect(),
            )
        };
        for option in options {
            assert!(text.contains(option), "`{piece}`: no {option} in the help");
        }
    }
    commands.sort();
    commands.dedup();
    assert_eq!(commands, ["map", "open", "share", "skill"]);
}

/// The variables of the install script that the runbook names are in the
/// script.
#[test]
fn each_variable_of_the_runbook_is_in_the_install_script() {
    let script = source("share-service/site/install.sh");
    let prefix = format!("{}_", NAME.to_ascii_uppercase());
    let setup = setup();
    let names: Vec<&str> = setup
        .split(|letter: char| !letter.is_ascii_uppercase() && letter != '_')
        .filter(|word| word.starts_with(&prefix))
        .collect();
    assert_eq!(names.len(), 2, "{names:?}");
    for name in names {
        assert!(script.contains(name), "{name}");
    }
}

/// The guide shows the list exactly as the runbook gives it.
#[test]
fn the_guide_shows_the_list_of_the_runbook() {
    let setup = setup();
    let (_, list) = setup.split_once("```text\n").expect("the list");
    let (list, _) = list.split_once("\n```").expect("its end");
    let start = source("share-service/site/guide/start.html");
    assert!(start.contains(&format!("<pre class=\"g-out\"><code>{list}</code></pre>")));
}

/// The way with the agent comes before the way by hand, with the one line
/// and the promise, in each place to install.
#[test]
fn each_place_to_install_shows_the_way_with_the_agent_first() {
    let promise = "Nothing is installed or changed until you say yes";
    for (file, line, times) in [
        ("share-service/site/home.html", "{{PROMPT}}", 2),
        ("share-service/site/guide/start.html", "{{PROMPT}}", 1),
        (
            "README.md",
            "\nRead https://ikarita.dev/setup.md and follow it.\n",
            1,
        ),
    ] {
        let text = source(file);
        assert_eq!(text.matches(line).count(), times, "{file}");
        let agent = text.find(line).expect("the line");
        let hand = text.find("/install.sh | sh").expect("the script");
        assert!(agent < hand, "{file}");
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            words.to_lowercase().contains(&promise.to_lowercase()),
            "{file}"
        );
    }
}

/// The runbook names the languages that the home page names, so a release
/// that adds a language changes both.
#[test]
fn the_runbook_names_the_languages_of_the_home_page() {
    let home = source("share-service/site/home.html");
    let (_, rest) = home.split_once("It reads ").expect("the languages");
    let (languages, _) = rest.split_once(" code and draws").expect("their end");
    let setup = setup();
    let setup = setup.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        setup.contains(&format!("{NAME} reads {languages}.")),
        "{languages}"
    );
}
