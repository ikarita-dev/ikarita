//! The tests of the text of the skill (10e, "The tests of the skill": the
//! header, the commands, the length and the tokens) and of its mark.

use std::fs;
use std::path::Path;

use yaml_rust2::{Yaml, YamlLoader};

use super::mark::mark;
use super::{SOURCE, text};
use crate::cli::args::{Parsed, parse};
use crate::cli::listing::topic_of;

/// The complete text of the skill in `15`, with the version `0.1.0`.
fn spec_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/spec/15-skill.md");
    let spec = fs::read_to_string(path).expect("the spec file");
    let open = "````markdown\n";
    let start = spec.find(open).expect("the block of the text") + open.len();
    let end = start + spec[start..].find("\n````\n").expect("its end") + 1;
    spec[start..end].to_owned()
}

/// The YAML of the header of the text.
fn header(text: &str) -> Yaml {
    let inside = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map(|(yaml, _)| yaml)
        .expect("a header");
    YamlLoader::load_from_str(inside)
        .expect("the header parses")
        .remove(0)
}

#[test]
fn the_text_is_the_text_of_the_spec() {
    assert_eq!(text("0.1.0"), spec_text());
}

#[test]
fn the_header() {
    let version = "3.4.5";
    let yaml = header(&text(version));
    let Yaml::Hash(keys) = &yaml else {
        panic!("the header is a map");
    };
    let names: Vec<&str> = keys.keys().filter_map(Yaml::as_str).collect();
    assert_eq!(names, ["name", "description", "license", "metadata"]);
    assert_eq!(yaml["name"].as_str(), Some("ikarita"));
    let description = yaml["description"].as_str().expect("a description");
    assert!((1..=1024).contains(&description.chars().count()));
    for words in [
        "docs/ikarita/",
        "No description in the code.",
        "merge conflict",
        "CI",
    ] {
        assert!(description.contains(words), "{words}");
    }
    assert_eq!(yaml["license"].as_str(), Some("MIT OR Apache-2.0"));
    let Yaml::Hash(metadata) = &yaml["metadata"] else {
        panic!("metadata is a map");
    };
    assert_eq!(metadata.len(), 1);
    assert_eq!(yaml["metadata"]["ikarita-version"].as_str(), Some(version));
}

/// Each code span of the text that starts with the name and a space.
fn command_spans(text: &str) -> Vec<String> {
    let mut spans = Vec::new();
    for line in text.lines().filter(|line| !line.trim().starts_with("```")) {
        let mut parts = line.split('`');
        parts.next();
        while let (Some(span), Some(_)) = (parts.next(), parts.next()) {
            if span.starts_with("ikarita ") && !spans.iter().any(|known| known == span) {
                spans.push(span.to_owned());
            }
        }
    }
    spans.sort();
    spans
}

#[test]
fn each_command_of_the_text_is_accepted() {
    let spans = command_spans(&text("0.1.0"));
    // A new command in the text fails here until a person adds it.
    assert_eq!(
        spans,
        [
            "ikarita check",
            "ikarita describe <path> '<what it does>' --by <tool>/<model>",
            "ikarita hooks",
            "ikarita map",
            "ikarita map --json --dry-run",
            "ikarita open",
            "ikarita share --days 7 --json",
            "ikarita template",
        ]
    );
    for span in spans {
        // The text of `describe` is one word in quotes.
        let span = span.replace("'<what it does>'", "<text>");
        let words: Vec<String> = span.split(' ').skip(1).map(str::to_owned).collect();
        // `open` comes with build step 17 (16c); until then the binary
        // does not have it.
        if words[0] == "open" && topic_of("open").is_none() {
            continue;
        }
        assert!(matches!(parse(&words), Parsed::Run(_)), "{span}");
    }
}

#[test]
fn the_length() {
    let text = text("0.1.0");
    // 115 lines since the section "Show the map to the person" (D537),
    // 120 since the case of the description file (29b, D520).
    assert!(text.lines().count() <= 120);
    for line in text
        .lines()
        .filter(|line| !line.starts_with("description:"))
    {
        assert!(line.chars().count() <= 78, "{line}");
    }
    assert!(text.ends_with(".\n") && !text.ends_with("\n\n"));
    assert!(!text.contains('\r'));
}

#[test]
fn the_tokens() {
    assert_eq!(SOURCE.matches("{{VERSION}}").count(), 1);
    assert!(!SOURCE.to_lowercase().contains("ikarita"));
    assert!(SOURCE.contains("name: {{NAME}}\n"));
    assert!(SOURCE.contains("  {{NAME}}-version: \"{{VERSION}}\"\n"));
    assert!(!text("0.1.0").contains("{{"));
}

#[test]
fn the_mark_of_a_file_of_the_tool() {
    assert_eq!(mark(text("0.0.9").as_bytes()), Some("0.0.9".to_owned()));
    let other = "---\nname: ikarita\nmetadata:\n  ikarita-version: \"7\"\n---\nx\n";
    assert_eq!(mark(other.as_bytes()), Some("7".to_owned()));
}

#[test]
fn a_foreign_file_has_no_mark() {
    for foreign in [
        "",
        "# A skill\n",
        "---\nname: ikarita\n",
        "---\nname: other\nmetadata:\n  ikarita-version: \"1\"\n---\n",
        "---\nname: ikarita\n---\n",
        "---\nname: ikarita\nikarita-version: \"1\"\n---\n",
        "---\nname: ikarita\nmetadata:\n  ikarita-version: 1\n---\n",
        "---\nname: ikarita\nmetadata:\n  ikarita-version: [1]\n---\n",
        "---\nname: [ikarita\n---\n",
        " ---\nname: ikarita\nmetadata:\n  ikarita-version: \"1\"\n---\n",
        "---\n- name\n---\n",
    ] {
        assert_eq!(mark(foreign.as_bytes()), None, "{foreign:?}");
    }
    assert_eq!(mark(b"---\nname: \xff\n---\n"), None);
    let deep = format!("---\nname: {}\n---\n", "[".repeat(100_000));
    assert_eq!(mark(deep.as_bytes()), None);
}

/// A header with the mark and the lines, as a file.
fn with_mark(lines: &str) -> String {
    format!("---\nname: ikarita\nmetadata:\n  ikarita-version: \"1\"\n{lines}---\nx\n")
}

#[test]
fn an_alias_bomb_has_no_mark() {
    let mut lines = String::from("a: &a [x, x, x, x, x, x, x, x, x]\n");
    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    for pair in names.windows(2) {
        let items = vec![format!("*{}", pair[0]); 9].join(", ");
        lines.push_str(&format!("{}: &{} [{items}]\n", pair[1], pair[1]));
    }
    let file = with_mark(&lines);
    assert!(file.len() < 1024);
    assert_eq!(mark(file.as_bytes()), None);
    // One anchor, or one alias, is enough to refuse the header.
    assert_eq!(mark(with_mark("a: &a x\n").as_bytes()), None);
    assert_eq!(mark(with_mark("a: *a\n").as_bytes()), None);
    assert_eq!(mark(with_mark("a: &a [x]\n").as_bytes()), None);
}

#[test]
fn a_deep_nesting_has_no_mark() {
    let block = format!("x:\n{}y\n", "- ".repeat(10_000));
    assert_eq!(mark(with_mark(&block).as_bytes()), None);
    let flow = format!("x: {}\n", "[".repeat(10_000));
    assert_eq!(mark(with_mark(&flow).as_bytes()), None);
    let maps = format!("x: {}\n", "{a: ".repeat(10_000));
    assert_eq!(mark(with_mark(&maps).as_bytes()), None);
    // A nesting of 60 levels is still a header.
    let fine = format!("x: {}1{}\n", "[".repeat(60), "]".repeat(60));
    assert_eq!(mark(with_mark(&fine).as_bytes()), Some("1".to_owned()));
}

#[test]
fn a_file_over_64_kib_has_no_mark() {
    let padding = "x".repeat(super::mark::MAX_BYTES);
    let file = format!("{}{padding}\n", text("0.0.9"));
    assert_eq!(mark(file.as_bytes()), None);
    let file = with_mark("");
    let padded = format!("{file}{}", "y".repeat(super::mark::MAX_BYTES - file.len()));
    assert_eq!(mark(padded.as_bytes()), Some("1".to_owned()));
}

#[test]
fn the_depth_limit_is_exactly_64() {
    // The map of the header is level 1; each `[` adds one level.
    let nested = |levels: usize| {
        let inner = levels - 1;
        with_mark(&format!("x: {}1{}\n", "[".repeat(inner), "]".repeat(inner)))
    };
    assert_eq!(mark(nested(64).as_bytes()), Some("1".to_owned()));
    assert_eq!(mark(nested(65).as_bytes()), None);
    let block = |levels: usize| with_mark(&format!("x:\n{}y\n", "- ".repeat(levels - 1)));
    assert_eq!(mark(block(64).as_bytes()), Some("1".to_owned()));
    assert_eq!(mark(block(65).as_bytes()), None);
}
