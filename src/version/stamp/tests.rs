//! The version that a run writes into the map (11c, "The builds").

use super::{Stamp, Stop, from_source, source_version, stamp};
use crate::version::{KeyLine, MapVersion};

fn exact(text: &str) -> MapVersion {
    MapVersion::Exact(text.to_owned())
}

fn plain(version: &str) -> Stamp {
    Stamp {
        version: version.to_owned(),
        raised: None,
        kept: None,
        adopted: false,
    }
}

#[test]
fn a_release_build_writes_its_version_on_a_new_map() {
    assert_eq!(stamp(None, "0.2.0", true), Ok(plain("0.2.0")));
}

#[test]
fn a_build_from_source_marks_a_new_map_with_source() {
    assert_eq!(stamp(None, "0.2.0", false), Ok(plain("0.2.0+source")));
    assert_eq!(
        stamp(None, "0.2.0-alpha.2", false),
        Ok(plain("0.2.0-alpha.2+source"))
    );
    // The build part of the tool gives way to the mark.
    assert_eq!(stamp(None, "0.2.0+abc", false), Ok(plain("0.2.0+source")));
}

#[test]
fn a_release_build_raises_an_older_map() {
    let map = exact("0.1.0");
    let mut expected = plain("0.2.0");
    expected.raised = Some("0.1.0".to_owned());
    assert_eq!(stamp(Some(&map), "0.2.0", true), Ok(expected));
}

#[test]
fn a_build_from_source_keeps_the_version_of_an_older_map() {
    let map = exact("0.1.0-alpha.1");
    let mut expected = plain("0.1.0-alpha.1");
    expected.kept = Some("0.1.0-alpha.1".to_owned());
    assert_eq!(stamp(Some(&map), "0.1.0-alpha.2", false), Ok(expected));
}

#[test]
fn a_build_from_source_keeps_a_map_of_the_same_order_as_written() {
    for text in ["0.2.0", "0.2.0+source", "0.2.0+abc"] {
        let map = exact(text);
        assert_eq!(stamp(Some(&map), "0.2.0", false), Ok(plain(text)), "{text}");
    }
}

#[test]
fn a_release_build_adopts_a_map_of_a_build_from_source_of_the_same_order() {
    let map = exact("0.2.0+source");
    let mut expected = plain("0.2.0");
    expected.adopted = true;
    assert_eq!(stamp(Some(&map), "0.2.0", true), Ok(expected));
}

#[test]
fn a_release_build_adopts_and_raises_an_older_map_of_a_build_from_source() {
    let map = exact("0.1.0-alpha.2+source");
    let mut expected = plain("0.1.0");
    expected.raised = Some("0.1.0-alpha.2+source".to_owned());
    expected.adopted = true;
    assert_eq!(stamp(Some(&map), "0.1.0", true), Ok(expected));
}

#[test]
fn a_release_build_does_not_adopt_a_plain_map_or_other_build_parts() {
    for text in ["0.2.0", "0.2.0+abc", "0.2.0+sources"] {
        let map = exact(text);
        assert_eq!(
            stamp(Some(&map), "0.2.0", true),
            Ok(plain("0.2.0")),
            "{text}"
        );
    }
}

#[test]
fn a_newer_map_stops_each_build_also_with_the_mark() {
    for release in [true, false] {
        for text in ["0.3.0", "0.3.0+source"] {
            let map = exact(text);
            assert_eq!(
                stamp(Some(&map), "0.2.0", release),
                Err(Stop::ToolOlder {
                    map: text.to_owned()
                }),
                "{text} {release}"
            );
        }
    }
}

#[test]
fn an_unreadable_key_stops_each_build() {
    let lines = vec![KeyLine {
        number: 2,
        line: "x-ikarita-version: 0.1.0".to_owned(),
    }];
    let map = MapVersion::Unreadable(lines.clone());
    for release in [true, false] {
        assert_eq!(
            stamp(Some(&map), "0.2.0", release),
            Err(Stop::Unreadable {
                lines: lines.clone()
            })
        );
    }
}

#[test]
fn the_mark_is_the_build_identifier_source() {
    assert!(from_source("0.2.0+source"));
    assert!(from_source("0.2.0-alpha.1+abc.source"));
    assert!(!from_source("0.2.0"));
    assert!(!from_source("0.2.0+sources"));
    assert!(!from_source("0.2.0-source"));
    assert_eq!(source_version("1.0.0-rc.1+x.y"), "1.0.0-rc.1+source");
}
