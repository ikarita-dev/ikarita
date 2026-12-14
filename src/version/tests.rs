//! The versions of a map (11c).

use super::{MapVersion, Rule, Version, readme_version, rule};

fn exact(text: &str) -> MapVersion {
    MapVersion {
        text: text.to_owned(),
        exact: true,
    }
}

/// The version text of a README, when the tool reads it exactly.
fn read(text: &str) -> Option<String> {
    readme_version(text)
        .filter(|version| version.exact)
        .map(|version| version.text)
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

#[test]
fn a_key_that_cannot_be_read_exactly_is_a_version_that_does_not_parse() {
    let header = |lines: &str| format!("---\ntype: Map\n{lines}\n---\n# Map\n");
    for (lines, text) in [
        ("x-ikarita-version: '9.9.9'", "'9.9.9'"),
        ("x-ikarita-version: 9.9.9", "9.9.9"),
        (
            "x-ikarita-version: \"9.9.9\" # a comment",
            "\"9.9.9\" # a comment",
        ),
        ("x-ikarita-version : \"0.0.1\"", "\"0.0.1\""),
        ("  x-ikarita-version: \"0.0.1\"", "\"0.0.1\""),
        ("\"x-ikarita-version\": \"0.0.1\"", "\"0.0.1\""),
        (
            "x-ikarita-version: \"0.0.1\"\nx-ikarita-version: \"9.9.9\"",
            "\"0.0.1\", \"9.9.9\"",
        ),
        ("x-ikarita-version: \"0.0\\.1\"", "\"0.0\\.1\""),
        ("x-ikarita-version:", "x-ikarita-version:"),
    ] {
        let version = readme_version(&header(lines)).unwrap_or_else(|| panic!("{lines}"));
        assert!(!version.exact, "{lines}");
        assert_eq!(version.text, text, "{lines}");
        assert_eq!(
            rule(Some(&version), "0.1.0"),
            Rule::ToolOlder {
                map: text.to_owned()
            },
            "{lines}"
        );
    }
    // Other keys are not the key.
    for lines in [
        "x-ikarita-versions: \"9.9.9\"",
        "y-x-ikarita-version: \"9.9.9\"",
    ] {
        assert_eq!(readme_version(&header(lines)), None, "{lines}");
    }
}
