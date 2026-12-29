//! The page "Commands" of the Docs of the site (D183): it shows the help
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
fn the_page_commands_of_the_docs_is_the_help_of_the_program() {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("share-service/site/docs/commands.html");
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
        "share-service/site/docs/commands.html does not show the help of `{command}` as the program prints it; copy this text into its block:\n{}",
        escaped(help.trim_end())
    );
}

/// The page "Limits" of the reference lists each general limit of the
/// map (D186): the interactive page no longer lists them, so this page is
/// where a reader finds them.
#[test]
fn the_page_limits_lists_each_general_limit() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("share-service/site/guide/limits.html");
    let page = std::fs::read_to_string(source).expect("the page");
    let start = page.find("id=\"not-there\"").expect("the section");
    let section = &page[start..start + page[start..].find("</section>").expect("its end")];
    for text in ikarita_core::GENERAL_NOT_LOOKED_FOR {
        assert!(
            section.contains(&format!("<li>{}</li>", escaped(text))),
            "the page does not list: {text}"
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

/// The site says where the program runs at Install, on the home page and in
/// the guide, and the README says the same (D108, D202, D943).
#[test]
fn each_place_to_install_says_that_windows_is_not_supported() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = |file: &str| std::fs::read_to_string(root.join(file)).expect(file);
    let home = source("share-service/site/home.html");
    let start = source("share-service/site/guide/start.html");
    for (page, text) in [("home", home.as_str()), ("start", start.as_str())] {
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

/// The README and the reference show the ways to install in their
/// order (D530, D711): the install script, cargo install with its needs,
/// then cargo binstall.
#[test]
fn the_ways_to_install_come_in_their_order() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = |file: &str| std::fs::read_to_string(root.join(file)).expect(file);
    let readme = source("README.md");
    let (_, install) = readme.split_once("## Install").expect("Install");
    let (install, _) = install.split_once("\n## ").expect("its end");
    let page = source("share-service/site/docs/install.html").replace("{{NAME}}", NAME);
    let (_, page) = page.split_once("id=\"install\"").expect("Install");
    let (page, _) = page.split_once("</section>").expect("its end");
    for (place, text) in [("README.md", words(install)), ("reference", words(page))] {
        let at = |needle: &str| {
            text.find(needle)
                .unwrap_or_else(|| panic!("{place} has no {needle}"))
        };
        let script = at("/install.sh | sh");
        let binstall = at(&format!("cargo binstall {NAME}@"));
        let install = at(&format!("cargo install {NAME} --locked"));
        assert!(script < install && install < binstall, "{place}");
        assert!(
            text.contains("needs Rust 1.89 or later and a C compiler"),
            "{place}"
        );
        assert!(!text.to_lowercase().contains("homebrew"), "{place}");
    }
}

/// A command works for each person that its heading names (D711):
/// cargo-binstall is an extra tool, so each place with its command says it
/// before the command, and the home page does not have the command.
#[test]
fn each_place_with_cargo_binstall_says_that_it_is_an_extra_tool() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = |file: &str| {
        let text = std::fs::read_to_string(root.join(file)).expect(file);
        words(&text.replace("{{NAME}}", NAME))
    };
    let home = source("share-service/site/home.html");
    assert!(!home.contains("binstall"), "home.html");
    for file in [
        "share-service/site/docs/install.html",
        "share-service/site/llms.txt",
        "README.md",
    ] {
        let text = source(file);
        let command = format!("cargo binstall {NAME}@");
        assert_eq!(text.matches(&command).count(), 1, "{file}");
        let (before, _) = text.split_once(&command).expect("the command");
        assert!(
            before.contains("an extra tool of cargo, there is no build:"),
            "{file}"
        );
    }
}

/// The page Settings and files names each variable that a command reads
/// (the list of the spec 10a), the proxy variables of `share` and the
/// variables of the install script, and no other one (39a).
#[test]
fn the_page_settings_names_each_variable() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = |file: &str| std::fs::read_to_string(root.join(file)).expect(file);
    let upper = NAME.to_ascii_uppercase();
    let is_variable = |text: &&str| {
        text.len() > 1
            && text.starts_with(|c: char| c.is_ascii_uppercase())
            && text.bytes().all(|b| b.is_ascii_uppercase() || b == b'_')
    };
    let spec = source("docs/spec/10a-commands.md");
    let (_, list) = spec
        .split_once("- Only these environment variables")
        .expect("the list");
    let (list, _) = list.split_once("\n- ").expect("its end");
    let mut expected: Vec<String> = list
        .split('`')
        .filter(is_variable)
        .map(str::to_owned)
        .collect();
    expected.extend(["HTTPS_PROXY", "ALL_PROXY", "NO_PROXY"].map(str::to_owned));
    let script = source("share-service/site/install.sh");
    expected.extend(
        script
            .lines()
            .filter_map(|line| line.strip_prefix("# {{NAME_UPPER}}_"))
            .filter_map(|line| line.split([' ', '=']).next())
            .map(|name| format!("{upper}_{name}")),
    );
    let page = source("share-service/site/docs/settings.html").replace("{{NAME_UPPER}}", &upper);
    let mut shown: Vec<String> = page
        .split("<th scope=\"row\">")
        .skip(1)
        .filter_map(|row| row.split_once("</th>"))
        .flat_map(|(cell, _)| cell.split(['<', '>', '=']).filter(is_variable))
        .map(str::to_owned)
        .collect();
    for names in [&mut expected, &mut shown] {
        names.sort();
        names.dedup();
    }
    assert!(expected.len() > 15, "{expected:?}");
    assert_eq!(shown, expected);
}
