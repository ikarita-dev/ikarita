//! The versions of a map (11c).

use super::{KeyLine, MapVersion, Rule, Version, readme_version, rule};

fn exact(text: &str) -> MapVersion {
    MapVersion::Exact(text.to_owned())
}

/// The version text of a README, when the tool reads it exactly.
fn read(text: &str) -> Option<String> {
    readme_version(text).and_then(|version| version.exact().map(str::to_owned))
}

fn key_line(number: usize, line: &str) -> KeyLine {
    KeyLine {
        number,
        line: line.to_owned(),
    }
}

#[test]
fn a_version_is_three_numbers() {
    assert!(Version::parse("0.1.0").is_some());
    assert!(Version::parse("10.20.30").is_some());
    for text in ["0.1", "0.1.0.0", "0.1.x", "", "0..1", "v0.1.0", "0.1.0-rc1"] {
        assert_eq!(Version::parse(text), None, "{text}");
    }
}

#[test]
fn versions_compare_number_by_number() {
    let older = |a: &str, b: &str| Version::parse(a) < Version::parse(b);
    assert!(older("0.9.0", "0.10.0"));
    assert!(older("0.1.9", "0.2.0"));
    assert!(older("1.2.3", "10.0.0"));
}

#[test]
fn the_rule_of_the_map_and_the_tool() {
    assert_eq!(rule(None, "0.1.0"), Rule::Same);
    assert_eq!(rule(Some(&exact("0.1.0")), "0.1.0"), Rule::Same);
    for text in ["not a version", "0.2.0-rc1", "99999999999999999999.0.0"] {
        assert_eq!(
            rule(Some(&exact(text)), "0.1.0"),
            Rule::ToolOlder {
                map: text.to_owned()
            }
        );
    }
    assert_eq!(
        rule(Some(&exact("0.3.0")), "0.2.1"),
        Rule::ToolOlder {
            map: "0.3.0".to_owned()
        }
    );
    assert_eq!(
        rule(Some(&exact("0.2.1")), "0.3.0"),
        Rule::MapOlder {
            map: "0.2.1".to_owned()
        }
    );
}

#[test]
fn the_version_of_a_readme() {
    let readme = "---\ntype: Map\nx-ikarita-format: \"1\"\nx-ikarita-version: \"0.2.0\"\n---\n";
    assert_eq!(read(readme).as_deref(), Some("0.2.0"));
    assert_eq!(readme_version("---\ntype: Map\n---\n"), None);
    assert_eq!(readme_version("x-ikarita-version: \"0.2.0\"\n"), None);
    assert_eq!(
        readme_version("---\ntype: Map\n---\nx-ikarita-version: \"0.2.0\"\n"),
        None
    );
}

#[test]
fn a_readme_with_cr_lf_has_its_version() {
    let text = "---\r\ntype: Map\r\nx-ikarita-version: \"9.9.9\"\r\n---\r\n# Map\r\n";
    assert_eq!(read(text), Some("9.9.9".to_owned()));
}

/// A key that the tool cannot read exactly is not a version: the rule
/// gives each line of the key as written, with its number, so that the
/// person can repair it (`version-unreadable`). `map` never writes over
/// it.
#[test]
fn a_key_that_cannot_be_read_exactly_is_unreadable() {
    let header = |lines: &str| format!("---\ntype: Map\n{lines}\n---\n# Map\n");
    let one = |line: &str| (line.to_owned(), vec![key_line(3, line)]);
    for (lines, expected) in [
        one("x-ikarita-version: '9.9.9'"),
        one("x-ikarita-version: 9.9.9"),
        one("x-ikarita-version: \"9.9.9\" # a comment"),
        one("x-ikarita-version : \"0.0.1\""),
        one("  x-ikarita-version: \"0.0.1\""),
        one("\"x-ikarita-version\": \"0.0.1\""),
        one("x-ikarita-version: \"0.0\\.1\""),
        one("x-ikarita-version:"),
        one("x-ikarita-version: >"),
        // The key anywhere in the line, in any letter case of its ASCII
        // letters (10b, step 2).
        one("meta: { x-ikarita-version: \"9.0.0\" }"),
        one("{ x-ikarita-version: \"9.0.0\" }"),
        one("X-IKARITA-VERSION: \"9.0.0\""),
        one("X-Ikarita-Version: \"0.1.0\""),
        one("? x-ikarita-version"),
        one("x-ikarita-versions: \"9.9.9\""),
        one("y-x-ikarita-version: \"9.9.9\""),
        one("description: \"see x-ikarita-version\""),
        (
            "x-ikarita-version: \"0.0.1\"\nx-ikarita-version: \"9.9.9\"".to_owned(),
            vec![
                key_line(3, "x-ikarita-version: \"0.0.1\""),
                key_line(4, "x-ikarita-version: \"9.9.9\""),
            ],
        ),
    ] {
        let version = readme_version(&header(&lines)).unwrap_or_else(|| panic!("{lines}"));
        assert_eq!(version, MapVersion::Unreadable(expected.clone()), "{lines}");
        assert_eq!(version.exact(), None, "{lines}");
        assert_eq!(
            rule(Some(&version), "0.1.0"),
            Rule::Unreadable { lines: expected },
            "{lines}"
        );
    }
    // A line with CR LF is given without its CR.
    let text = "---\r\nx-ikarita-version: '0.1.0'\r\n---\r\n";
    assert_eq!(
        readme_version(text),
        Some(MapVersion::Unreadable(vec![key_line(
            2,
            "x-ikarita-version: '0.1.0'"
        )]))
    );
    // A key written with YAML escapes is out of scope (10b, step 2):
    // the line does not hold the text of the key.
    let escaped = "\"x-ikarita-versi\\u006fn\": \"9.9.9\"";
    assert_eq!(readme_version(&header(escaped)), None);
    // A line with no text of the key is not the key.
    assert_eq!(readme_version(&header("x-ikarita-format: \"1\"")), None);
}
