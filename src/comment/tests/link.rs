//! The link to the map (D1121): with it, the comment has no command.

use super::super::{Facts, Form, Link, comment_json, markdown};
use super::{COMMAND, change, part, urls};
use ikarita_model::{FORMAT, Map};

fn both(expires: &str) -> (String, serde_json::Value) {
    let used = urls(1);
    let own = change(vec![part("app/a.rb", &used)], used);
    let map = Map {
        format: FORMAT,
        parts: Vec::new(),
        relations: Vec::new(),
        not_looked_for: Vec::new(),
        left_out: Vec::new(),
        not_read: Vec::new(),
    };
    let link = Link {
        url: "https://a.example/s/id#k=key&view=change".to_owned(),
        expires: expires.to_owned(),
    };
    let facts = Facts {
        touched: &own,
        map: &map,
        commit: "0123456789abcdef",
        uncommitted: false,
        describes: false,
        link: Some(&link),
        command: COMMAND,
    };
    let text = markdown(&facts, Form::default()).expect("a text");
    let json = comment_json(&facts, "base", Some(&text));
    (text, json)
}

#[test]
fn the_link_is_below_the_first_sentence_with_its_last_day() {
    let (text, json) = both("2027-01-05T08:15:42Z");
    let lines: Vec<&str> = text.lines().skip(1).take(4).collect();
    let link = "[See this change on the map](https://a.example/s/id#k=key&view=change). The link works until 5 January 2027.";
    let first = "**1 part changed. 1 of 9000 URLs uses it.**";
    assert_eq!(lines, [first, "", link, ""]);
    assert!(!text.contains(COMMAND));
    assert_eq!(json["map"]["expires"], "2027-01-05T08:15:42Z");
    assert_eq!(json["map"]["command"], COMMAND);
}

#[test]
fn each_month_has_its_name() {
    for (time, day) in [
        ("2026-12-31T23:59:59Z", "31 December 2026"),
        ("2028-02-29T00:00:00Z", "29 February 2028"),
        ("2027-13-01T00:00:00Z", "2027-13-01"),
    ] {
        assert!(both(time).0.contains(&format!("until {day}.")), "{time}");
    }
}
