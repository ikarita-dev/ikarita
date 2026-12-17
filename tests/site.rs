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

/// Each place where a reader decides to install says the platforms (D108):
/// macOS and Linux, and not Windows. On the home page and the page "Start"
/// it comes before the install command, so nobody misses it.
#[test]
fn the_install_text_says_that_windows_is_not_supported() {
    const PLATFORMS: &str =
        "runs on macOS and Linux, on arm64 and x86-64. Windows is not supported yet.";
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (file, section) in [
        ("share-service/site/home.html", "id=\"install\""),
        ("share-service/site/guide/start.html", "id=\"install\""),
        ("README.md", "## Install"),
    ] {
        let text = std::fs::read_to_string(root.join(file)).expect("the file");
        let start = text.find(section).expect("the install section");
        let said = text[start..]
            .find(PLATFORMS)
            .unwrap_or_else(|| panic!("{file} does not say: {PLATFORMS}"));
        let command = text[start..].find("cargo install").expect("the command");
        assert!(said < command, "{file} says the platforms after the command");
    }
}
