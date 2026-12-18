//! The help texts and the version (10a, 10b, 10e "Help"): each help is
//! equal, byte for byte, to the text of the spec, with the version
//! `0.1.0`; each line has at most 78 characters.

use std::fs;
use std::path::Path;

use super::harness::{TestRepo, with_spec_version};

/// The first block of `text` after the line `after` (and after the line
/// `under`, when it is given) in the spec file.
pub fn spec_block(file: &str, under: Option<&str>, after: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/spec")
        .join(file);
    let text = fs::read_to_string(path).expect("the spec file");
    let start = under.map_or(0, |under| text.find(under).expect("the heading"));
    let rest = &text[start..];
    let rest = &rest[rest.find(after).expect("the line before the help")..];
    let open = "```text\n";
    let rest = &rest[rest.find(open).expect("the block") + open.len()..];
    rest[..rest.find("```\n").expect("the end of the block")].to_owned()
}

/// True when the binary has the command: `ikarita help <command>` exits
/// 0, where a command that the binary does not have is a usage error
/// (10a).
pub fn binary_has(command: &str) -> bool {
    let repo = TestRepo::new();
    repo.run(&["help", command]).code == Some(0)
}

/// The commands of the help of the tool in the spec, in their order.
fn spec_commands() -> Vec<String> {
    let block = spec_block("10a-commands.md", None, "The help of the tool, exactly:");
    block
        .split("Commands:\n")
        .nth(1)
        .and_then(|rest| rest.split("\n\n").next())
        .expect("the commands of the help")
        .lines()
        .filter_map(|line| line.split_whitespace().next().map(str::to_owned))
        .collect()
}

/// The commands that the binary has, in the order of the help (10a).
pub fn commands_of_binary() -> Vec<String> {
    spec_commands()
        .into_iter()
        .filter(|command| binary_has(command))
        .collect()
}

/// The repair of the message `unknown command` (10d): the commands that
/// the binary has, except `hook`.
pub fn the_commands_are() -> String {
    let names: Vec<String> = commands_of_binary()
        .into_iter()
        .filter(|command| command != "hook")
        .collect();
    let listed = match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    };
    format!("The commands are {listed}. Run \"ikarita --help\".")
}

/// The help of the tool in the spec, without the lines of each command
/// that the binary does not have yet (10a, "Help and version").
fn tool_help() -> String {
    let block = spec_block("10a-commands.md", None, "The help of the tool, exactly:");
    let has = commands_of_binary();
    let mut text = String::new();
    let mut section = "";
    for line in block.split_inclusive('\n') {
        let indented = line.starts_with(' ');
        if !indented {
            section = line.trim_end();
        }
        let command = match section {
            _ if !indented => None,
            "Commands:" => line.split_whitespace().next(),
            "Examples:" => line.split_whitespace().nth(1),
            _ => None,
        };
        if command.is_none_or(|command| has.iter().any(|known| known == command)) {
            text.push_str(line);
        }
    }
    text
}

/// The help of `map` in the spec, without the paragraph of the setup
/// before the binary has the setup and `hook` (10b).
fn map_help() -> String {
    let block = spec_block(
        "10b-commands-map-check.md",
        Some("# ikarita map"),
        "## The help",
    );
    if binary_has("hook") {
        return block;
    }
    let start = block
        .find("The first map of a repository")
        .expect("the paragraph of the setup");
    let end = start + block[start..].find("\n\n").expect("its end") + 2;
    format!("{}{}", &block[..start], &block[end..])
}

fn check_help() -> String {
    spec_block(
        "10b-commands-map-check.md",
        Some("# ikarita check"),
        "## The help",
    )
}

fn skill_help() -> String {
    spec_block(
        "10c-commands-open-skill.md",
        Some("# ikarita skill"),
        "Exit 0 when each target",
    )
}

pub fn help_of(repo: &TestRepo, args: &[&str]) -> String {
    let ran = repo.run(args);
    assert_eq!(ran.code, Some(0), "{args:?}");
    assert_eq!(ran.stderr, "", "{args:?}");
    with_spec_version(&ran.stdout)
}

#[test]
fn the_help_of_the_tool_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    for args in [
        &[][..],
        &["--help"],
        &["-h"],
        &["help"],
        &["--bogus", "--help"],
    ] {
        assert_eq!(help_of(&repo, args), tool_help(), "{args:?}");
    }
}

#[test]
fn the_help_of_map_and_check_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    for args in [
        &["map", "--help"][..],
        &["map", "-h"],
        &["help", "map"],
        &["map", "--bogus", "--help"],
        &["map", "extra", "--json", "-h"],
    ] {
        assert_eq!(help_of(&repo, args), map_help(), "{args:?}");
    }
    for args in [
        &["check", "--help"][..],
        &["help", "check"],
        &["check", "--dry-run", "-h"],
    ] {
        assert_eq!(help_of(&repo, args), check_help(), "{args:?}");
    }
}

/// The help of `open` in the spec (10c).
fn open_help() -> String {
    spec_block(
        "10c-commands-open-skill.md",
        Some("# ikarita open"),
        "## The help",
    )
}

#[test]
fn the_help_of_open_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    for args in [
        &["open", "--help"][..],
        &["help", "open"],
        &["open", "view=x", "--out", "-h"],
    ] {
        assert_eq!(help_of(&repo, args), open_help(), "{args:?}");
    }
}

/// The help of `hook` in the spec (10c).
fn hook_help() -> String {
    spec_block(
        "10c-commands-open-skill.md",
        Some("# ikarita hook\n"),
        "Its help:",
    )
}

#[test]
fn the_help_of_hook_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    for args in [
        &["hook", "--help"][..],
        &["help", "hook"],
        &["hook", "pre-commit", "-h"],
    ] {
        assert_eq!(help_of(&repo, args), hook_help(), "{args:?}");
    }
}

/// The help of `hooks` in the spec (10c, D188).
fn hooks_help() -> String {
    spec_block(
        "10c-commands-open-skill.md",
        Some("# ikarita hooks"),
        "Its help:",
    )
}

#[test]
fn the_help_of_hooks_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    for args in [
        &["hooks", "--help"][..],
        &["help", "hooks"],
        &["hooks", "--json", "-h"],
    ] {
        assert_eq!(help_of(&repo, args), hooks_help(), "{args:?}");
    }
}

#[test]
fn the_help_of_skill_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    for args in [
        &["skill", "--help"][..],
        &["help", "skill"],
        &["skill", "--print", "--dir", "x", "-h"],
        &["skill", "--dir", "--help"],
    ] {
        assert_eq!(help_of(&repo, args), skill_help(), "{args:?}");
    }
}

/// The helps of `share` and `unshare` in the spec (10c).
fn share_helps() -> (String, String) {
    let under = Some("# ikarita share and ikarita unshare");
    let file = "10c-commands-open-skill.md";
    (
        spec_block(file, under, "Help texts:"),
        spec_block(file, under, "  ikarita share --list\n"),
    )
}

#[test]
fn the_help_of_share_and_unshare_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    let (share, unshare) = share_helps();
    for args in [
        &["share", "--help"][..],
        &["help", "share"],
        &["share", "--list", "--days", "x", "-h"],
    ] {
        assert_eq!(help_of(&repo, args), share, "{args:?}");
    }
    for args in [
        &["unshare", "--help"][..],
        &["help", "unshare"],
        &["unshare", "a", "b", "-h"],
    ] {
        assert_eq!(help_of(&repo, args), unshare, "{args:?}");
    }
}

#[test]
fn each_line_of_a_help_has_at_most_78_characters() {
    for text in [
        tool_help(),
        map_help(),
        check_help(),
        skill_help(),
        hook_help(),
        hooks_help(),
        open_help(),
        share_helps().0,
        share_helps().1,
    ] {
        for line in text.lines() {
            assert!(line.chars().count() <= 78, "{line}");
        }
    }
}

#[test]
fn the_help_lists_only_the_commands_of_the_binary() {
    let repo = TestRepo::new();
    let help = help_of(&repo, &["--help"]);
    for command in spec_commands() {
        let listed = help.contains(&format!("\n  {command} "));
        assert_eq!(listed, binary_has(&command), "{command}");
    }
    assert!(binary_has("open"), "this version has open (16c, step 17)");
    let setup = help_of(&repo, &["map", "--help"]).contains("hooks");
    assert_eq!(setup, binary_has("hook"));
}

#[test]
fn the_help_runs_outside_a_repository() {
    let repo = TestRepo::new();
    let outside = repo.folder().join("tmp");
    let ran = repo
        .command(&["map", "--help"])
        .current_dir(outside)
        .output();
    let ran = super::harness::ran(ran.expect("the binary runs"));
    assert_eq!(ran.code, Some(0));
    assert_eq!(with_spec_version(&ran.stdout), map_help());
}

#[test]
fn the_version() {
    let repo = TestRepo::new();
    let ran = repo.run(&["--version"]);
    assert_eq!(ran.code, Some(0));
    assert_eq!(
        ran.stdout,
        format!("ikarita {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(ran.stderr, "");
}
