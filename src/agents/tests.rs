use std::ffi::OsString;
use std::fs;

use super::block::has_markers;
use super::{AGENTS, CLAUDE, Merged, block, imports_agents, merged, turned_off, write_blocks};
use crate::output::Output;
use crate::settings::Template;

fn changed(merged: Merged) -> String {
    match merged {
        Merged::Changed(text) => text,
        other => panic!("not changed: {other:?}"),
    }
}

#[test]
fn the_block_has_its_markers_and_the_version() {
    let text = block("0.1.0", None);
    assert!(text.starts_with("<!-- ikarita:start 0.1.0 -->\n"));
    assert!(text.ends_with("<!-- ikarita:end -->\n"));
    assert!(text.contains("docs/ikarita/README.md"));
    assert!(text.contains("Never edit `docs/ikarita/` by hand."));
    // Both states wrap at the same width as the rest of the block.
    for template in [None, Some(Template::Doc), Some(Template::File)] {
        let text = block("0.1.0", template);
        for line in text.lines().filter(|line| !line.starts_with("<!--")) {
            assert!(
                line.chars().count() <= 76,
                "{} columns: {line}",
                line.chars().count()
            );
        }
    }
}

#[test]
fn no_file_gives_the_block_alone() {
    assert_eq!(changed(merged(None, "0.1.0", None)), block("0.1.0", None));
}

#[test]
fn a_file_with_no_block_gets_it_at_its_end_and_keeps_its_text() {
    let text = "# Rules\n\nUse tabs.";
    let out = changed(merged(Some(text), "0.1.0", None));
    assert_eq!(
        out,
        format!("# Rules\n\nUse tabs.\n\n{}", block("0.1.0", None))
    );
    let empty = changed(merged(Some(""), "0.1.0", None));
    assert_eq!(empty, block("0.1.0", None));
}

#[test]
fn an_older_block_is_replaced_and_the_text_around_it_stays() {
    let text = format!("# Rules\n\n{}\nAfter.\n", block("0.0.9", None));
    let out = changed(merged(Some(&text), "0.1.0", None));
    assert_eq!(
        out,
        format!("# Rules\n\n{}\nAfter.\n", block("0.1.0", None))
    );
    assert_eq!(merged(Some(&out), "0.1.0", None), Merged::Same);
}

#[test]
fn an_edited_block_of_the_same_version_is_written_again() {
    let text = block("0.1.0", None).replace("Before you change code", "Before");
    assert_eq!(
        changed(merged(Some(&text), "0.1.0", None)),
        block("0.1.0", None)
    );
}

#[test]
fn a_newer_block_is_kept() {
    let text = block("0.2.0", None);
    assert_eq!(merged(Some(&text), "0.1.0", None), Merged::Same);
}

#[test]
fn broken_markers_change_nothing() {
    let start = "<!-- ikarita:start 0.1.0 -->\n";
    let end = "<!-- ikarita:end -->\n";
    for text in [
        format!("a\n{start}b\n"),
        format!("a\n{end}b\n"),
        format!("{end}{start}"),
        format!("{start}{end}{start}{end}"),
    ] {
        assert_eq!(merged(Some(&text), "0.1.0", None), Merged::Broken, "{text}");
    }
}

#[test]
fn the_block_takes_the_line_ends_of_the_file() {
    let out = changed(merged(Some("a\r\n"), "0.1.0", None));
    assert_eq!(
        out,
        format!("a\r\n\r\n{}", block("0.1.0", None).replace('\n', "\r\n"))
    );
    assert_eq!(merged(Some(&out), "0.1.0", None), Merged::Same);
}

#[test]
fn the_import_of_agents_md() {
    assert!(imports_agents("See @AGENTS.md for the rules.\n"));
    assert!(imports_agents("@./AGENTS.md\n"));
    assert!(!imports_agents("Read AGENTS.md.\n"));
    assert!(has_markers(&block("0.1.0", None)));
    assert!(!has_markers("<!-- other -->\n"));
}

#[test]
fn ci_and_the_variable_turn_it_off() {
    let env = |key: &str, value: &str| vec![(OsString::from(key), OsString::from(value))];
    assert!(turned_off(&env("CI", "true")));
    assert!(turned_off(&env("GITHUB_ACTIONS", "true")));
    assert!(turned_off(&env("IKARITA_NO_AGENTS", "1")));
    assert!(!turned_off(&env("IKARITA_NO_AGENTS", "")));
    assert!(!turned_off(&[]));
}

/// A folder of the test, empty.
fn folder(name: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("agents-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the folder");
    folder
}

fn write(root: &std::path::Path) -> Vec<&'static str> {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut output = Output::new(&mut out, &mut err, false, false);
    write_blocks(root, ("0.1.0", None), &mut output)
        .into_iter()
        .map(|written| written.name)
        .collect()
}

#[test]
fn agents_md_is_made_and_claude_md_only_gets_the_block_when_it_does_not_import() {
    let root = folder("files");
    assert_eq!(write(&root), [AGENTS]);
    assert!(!root.join(CLAUDE).exists(), "CLAUDE.md is never made");
    assert_eq!(
        write(&root),
        Vec::<&str>::new(),
        "a second run writes nothing"
    );
    fs::write(root.join(CLAUDE), "# Claude\n\n@AGENTS.md\n").expect("write");
    assert_eq!(write(&root), Vec::<&str>::new());
    fs::write(root.join(CLAUDE), "# Claude\n").expect("write");
    assert_eq!(write(&root), [CLAUDE]);
    let claude = fs::read_to_string(root.join(CLAUDE)).expect("read");
    assert_eq!(claude, format!("# Claude\n\n{}", block("0.1.0", None)));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_link_is_never_written() {
    let root = folder("link");
    fs::write(root.join("other.md"), "x\n").expect("write");
    std::os::unix::fs::symlink("other.md", root.join(AGENTS)).expect("link");
    std::os::unix::fs::symlink(AGENTS, root.join(CLAUDE)).expect("link");
    assert_eq!(write(&root), Vec::<&str>::new());
    assert_eq!(
        fs::read_to_string(root.join("other.md")).expect("read"),
        "x\n"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_block_follows_the_state_of_the_template() {
    // D355: before a template, agents add no description comments and
    // name `ikarita template`; after it, they write each description.
    let before = block("0.1.0", None);
    assert!(before.contains("Do not add description comments that nobody asked for"));
    assert!(before.contains("tell them to run `ikarita template`"));
    assert!(!before.contains("fails on them"));
    let after = block("0.1.0", Some(Template::Doc));
    assert!(
        after.contains("in the\n   template of `ikarita.toml`"),
        "{after}"
    );
    assert!(after.contains("`ikarita check` in CI fails on them"));
    let changed = changed(merged(Some(&before), "0.1.0", Some(Template::Doc)));
    assert_eq!(changed, after);
    assert_eq!(
        merged(Some(&after), "0.1.0", Some(Template::Doc)),
        Merged::Same
    );
}

/// In file mode, no agent adds a description comment to a code file
/// (D520).
#[test]
fn in_file_mode_the_block_names_the_command() {
    let text = block("0.1.0", Some(Template::File));
    assert!(text.contains("`ikarita describe <path> \"<what it does>\" --by <your tool/model>`"));
    assert!(text.contains("Never add description comments to code files."));
    assert!(!text.contains("at the top of the file"), "{text}");
    for other in [None, Some(Template::Doc)] {
        assert!(!block("0.1.0", other).contains("ikarita describe"));
    }
}
