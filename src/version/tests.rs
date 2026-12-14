//! The versions of a map (11c).

use std::cmp::Ordering;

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
fn a_version_is_semver() {
    for text in [
        "0.1.0",
        "10.20.30",
        "0.1.0-alpha.1",
        "1.0.0-rc.1+build.5",
        "1.0.0+20261213",
        "1.0.0-x-y-z.--",
        "1.0.0-0.3.7",
        "1.0.0-alpha0.valid",
        "1.2.0-18446744073709551616",
        "1.2.0-alpha.99999999999999999999999999999999999999",
        "1.0.0+0.build.1-rc.10000aaa-kk-0.1",
        "18446744073709551615.0.0",
    ] {
        assert!(Version::parse(text).is_some(), "{text}");
    }
}

#[test]
fn the_forms_that_do_not_parse() {
    for text in [
        "",
        "0.1",
        "0.1.0.0",
        "0.1.x",
        "0..1",
        "v0.1.0",
        " 0.1.0",
        "0.1.0 ",
        "01.0.0",
        "0.01.0",
        "0.1.00",
        "-1.0.0",
        "+1.0.0",
        "18446744073709551616.0.0",
        "0.1.0-",
        "0.1.0+",
        "0.1.0-alpha.",
        "0.1.0-.alpha",
        "0.1.0-alpha..1",
        "0.1.0-alpha.01",
        "0.1.0-00",
        "0.1.0-alpha_1",
        "0.1.0-alpha+",
        "0.1.0+build.",
        "0.1.0+build..1",
        "0.1.0+build+1",
        "0.1.0+bu_ild",
        "0.1.0-é",
        "1.0.0-alpha+beta+gamma",
    ] {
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

fn version(text: &str) -> Version {
    Version::parse(text).unwrap_or_else(|| panic!("{text}"))
}

/// The chain of SemVer 2.0 §11: each version is lower than the next.
#[test]
fn versions_compare_by_semver_11() {
    let chain = [
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-alpha.beta",
        "1.0.0-beta",
        "1.0.0-beta.2",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
        "1.0.1-0",
        "1.0.1",
    ];
    for (index, lower) in chain.iter().enumerate() {
        for higher in &chain[index + 1..] {
            assert!(version(lower) < version(higher), "{lower} < {higher}");
            assert!(version(higher) > version(lower), "{higher} > {lower}");
        }
    }
    assert!(version("0.1.0-alpha.1") < version("0.1.0"));
    assert!(version("0.1.0-alpha.1") < version("0.1.0-alpha.2"));
    assert!(version("0.1.0-alpha.9") < version("0.1.0-alpha.10"));
    // A numeric identifier has no limit of size: it compares by its
    // length, then by its bytes.
    let large = [
        "1.2.0-9",
        "1.2.0-18446744073709551615",
        "1.2.0-18446744073709551616",
        "1.2.0-100000000000000000000000000000000000000",
        "1.2.0-100000000000000000000000000000000000001",
        "1.2.0-0a",
    ];
    for pair in large.windows(2) {
        assert!(
            version(pair[0]) < version(pair[1]),
            "{} < {}",
            pair[0],
            pair[1]
        );
    }
    assert_eq!(
        version("1.2.0-18446744073709551616"),
        version("1.2.0-18446744073709551616+build")
    );
    // Text in ASCII order: upper case before lower case, `-` before digits.
    assert!(version("1.0.0-Beta") < version("1.0.0-alpha"));
    assert!(version("1.0.0--") < version("1.0.0-0a"));
    // A number is lower than a text, also a text of digits and letters.
    assert!(version("1.0.0-999") < version("1.0.0-0a"));
}

/// The build part has no effect on the order.
#[test]
fn the_build_part_is_ignored() {
    assert_eq!(version("1.0.0+a").cmp(&version("1.0.0+b")), Ordering::Equal);
    assert_eq!(version("1.0.0+a"), version("1.0.0"));
    assert_eq!(
        version("1.0.0-rc.1+zzz").cmp(&version("1.0.0-rc.1")),
        Ordering::Equal
    );
    assert!(version("1.0.0-rc.1+zzz") < version("1.0.0+aaa"));
}

/// The version of this build always parses, so the rule of the versions
/// is never off.
#[test]
fn the_version_of_the_tool_parses() {
    assert!(Version::parse(env!("CARGO_PKG_VERSION")).is_some());
}

/// A map of a pre-release follows the same rule (D157).
#[test]
fn a_map_of_a_pre_release() {
    assert_eq!(
        rule(Some(&exact("0.1.0-alpha.2")), "0.1.0-alpha.1"),
        Rule::ToolOlder {
            map: "0.1.0-alpha.2".to_owned()
        }
    );
    assert_eq!(
        rule(Some(&exact("0.1.0-alpha.1")), "0.1.0"),
        Rule::MapOlder {
            map: "0.1.0-alpha.1".to_owned()
        }
    );
    assert_eq!(
        rule(Some(&exact("0.1.0")), "0.1.0-alpha.1"),
        Rule::ToolOlder {
            map: "0.1.0".to_owned()
        }
    );
    assert_eq!(
        rule(Some(&exact("0.1.0-alpha.1")), "0.1.0-alpha.1"),
        Rule::Same
    );
    assert_eq!(
        rule(Some(&exact("0.1.0-alpha.1+other")), "0.1.0-alpha.1"),
        Rule::Same
    );
}

#[test]
fn the_rule_of_the_map_and_the_tool() {
    assert_eq!(rule(None, "0.1.0"), Rule::Same);
    assert_eq!(rule(Some(&exact("0.1.0")), "0.1.0"), Rule::Same);
    for text in [
        "not a version",
        "0.2.0-rc1",
        "0.1.0-",
        "01.0.0",
        "99999999999999999999.0.0",
    ] {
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
