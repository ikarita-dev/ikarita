//! The page "Commands" of the guide of the site (D183): it shows the help
//! of each command exactly as the program prints it, so this test fails
//! when the help changes and the page does not.

// The test runs the program itself, as the other tests of the commands.
#![allow(clippy::disallowed_types)]

use std::path::Path;
use std::process::Command;

use ikarita_model::NAME;

/// A text as the source of the page holds it: escaped for HTML.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[test]
fn the_page_commands_of_the_guide_is_the_help_of_the_program() {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("share-service/site/guide/commands.html");
    let page = std::fs::read_to_string(source)
        .expect("the page")
        .replace("{{NAME_UPPER}}", &NAME.to_ascii_uppercase())
        .replace("{{NAME}}", NAME)
        .replace("{{VERSION}}", env!("CARGO_PKG_VERSION"));
    let help = |arguments: &[&str]| {
        let ran = Command::new(env!("CARGO_BIN_EXE_ikarita"))
            .args(arguments)
            .arg("--help")
            .output()
            .expect("the program runs");
        assert!(ran.status.success());
        String::from_utf8(ran.stdout).expect("UTF-8")
    };
    let tool = help(&[]);
    assert_shown(&page, &tool, NAME);

    // Each command that the help lists, except `hook`, which is only for
    // the git hooks.
    let commands: Vec<&str> = tool
        .lines()
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_whitespace().next())
        .filter(|command| *command != "hook")
        .collect();
    assert!(commands.len() >= 6, "{commands:?}");
    for command in commands {
        assert_shown(&page, &help(&[command]), command);
    }
}

fn assert_shown(page: &str, help: &str, command: &str) {
    let block = format!("<code>{}</code></pre>", escaped(help.trim_end()));
    assert!(
        page.contains(&block),
        "share-service/site/guide/commands.html does not show the help of `{command}` as the program prints it; copy this text into its block:\n{}",
        escaped(help.trim_end())
    );
}

/// The page "Read the map" of the guide lists each general limit of the
/// map (D186): the interactive page no longer lists them, so the guide is
/// where a reader finds them.
#[test]
fn the_page_read_the_map_lists_each_general_limit() {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("share-service/site/guide/read-the-map.html");
    let page = std::fs::read_to_string(source).expect("the page");
    let start = page.find("id=\"not-there\"").expect("the section");
    let section = &page[start..start + page[start..].find("</section>").expect("its end")];
    for text in ikarita_core::GENERAL_NOT_LOOKED_FOR {
        assert!(
            section.contains(&format!("<li>{}</li>", escaped(text))),
            "the guide does not list: {text}"
        );
    }
}

/// The text of a source without its tags, with one space for each space or
/// line break, so that a test does not depend on where a line ends.
fn words(source: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for letter in source.chars() {
        match letter {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => text.push(letter),
            _ => {}
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The site says where the program runs in the hero and at Install, the
/// guide says it at Install, and the README says the same (D108, D202).
#[test]
fn each_place_to_install_says_that_windows_is_not_supported() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = |file: &str| std::fs::read_to_string(root.join(file)).expect(file);
    let home = source("share-service/site/home.html");
    let (hero, rest) = home.split_once("id=\"map\"").expect("the live map");
    assert!(
        words(hero).contains("For macOS and Linux. Windows is not supported yet."),
        "the hero"
    );
    let start = source("share-service/site/guide/start.html");
    for (page, text) in [("home", rest), ("start", start.as_str())] {
        let (_, install) = text.split_once("id=\"install\"").expect("Install");
        let (install, _) = install.split_once("</section>").expect("its end");
        assert_eq!(install.matches("{{PLATFORMS}}").count(), 1, "{page}");
    }
    let readme = source("README.md");
    let (_, install) = readme.split_once("## Install").expect("Install");
    assert!(
        words(install).starts_with(&format!(
            "{NAME} runs on macOS and Linux, on arm64 and x86-64. Windows is not supported yet."
        )),
        "README.md"
    );
}

/// The README and the page `Start` show the ways to install in their
/// order (D530): the install script, cargo binstall, then cargo install
/// with its needs. The home page and the guide show the one prompt for an
/// agent (D538).
#[test]
fn the_ways_to_install_come_in_their_order() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = |file: &str| std::fs::read_to_string(root.join(file)).expect(file);
    let readme = source("README.md");
    let (_, install) = readme.split_once("## Install").expect("Install");
    let (install, _) = install.split_once("### Binaries").expect("Binaries");
    let start = source("share-service/site/guide/start.html").replace("{{NAME}}", NAME);
    let (_, start) = start.split_once("id=\"install\"").expect("Install");
    let (start, _) = start.split_once("</section>").expect("its end");
    for (place, text) in [("README.md", words(install)), ("start", words(start))] {
        let at = |needle: &str| {
            text.find(needle)
                .unwrap_or_else(|| panic!("{place} has no {needle}"))
        };
        let script = at("/install.sh | sh");
        let binstall = at(&format!("cargo binstall {NAME}@"));
        let install = at(&format!("cargo install {NAME} --locked"));
        assert!(script < binstall && binstall < install, "{place}");
        assert!(
            text.contains("needs Rust 1.89 or later and a C compiler"),
            "{place}"
        );
        assert!(!text.to_lowercase().contains("homebrew"), "{place}");
    }
    for page in [
        "share-service/site/home.html",
        "share-service/site/guide/use-it-with-your-agent.html",
    ] {
        assert_eq!(source(page).matches("{{PROMPT}}").count(), 1, "{page}");
    }
}
