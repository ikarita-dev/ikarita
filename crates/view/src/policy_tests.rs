//! The content policy of the local page (12g, "The content policy"): it
//! is in the page before each script and style, it allows no outside
//! source and nothing inline but the blocks of the page, and each inline
//! script and style block of the page matches one hash of it.

use std::collections::BTreeSet;

use super::local_page;
use super::policy::hash_source;

const META: &str = "<meta http-equiv=\"Content-Security-Policy\" content=\"";

fn page() -> String {
    local_page(
        "0.1.0",
        "{\"snapshot\":1,\"label\":\"</script><script>alert(1)</script>\"}\n",
    )
}

/// The directives of the policy of the page, by name.
fn directives(page: &str) -> Vec<(String, Vec<String>)> {
    let start = page.find(META).expect("the policy") + META.len();
    let text = &page[start..start + page[start..].find('"').expect("its end")];
    text.split(';')
        .map(|directive| {
            let mut words = directive.split_whitespace().map(str::to_owned);
            let name = words.next().expect("a directive name");
            (name, words.collect())
        })
        .collect()
}

/// The texts of the blocks `<tag>…</tag>` with no attribute.
fn blocks(page: &str, tag: &str) -> BTreeSet<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    page.match_indices(&open)
        .map(|(at, _)| {
            let start = at + open.len();
            page[start..start + page[start..].find(&close).expect("the end")].to_owned()
        })
        .collect()
}

fn sources(all: &[(String, Vec<String>)], name: &str) -> BTreeSet<String> {
    all.iter()
        .find(|(directive, _)| directive == name)
        .unwrap_or_else(|| panic!("no {name}"))
        .1
        .iter()
        .cloned()
        .collect()
}

#[test]
fn the_policy_comes_before_each_script_and_style() {
    let page = page();
    assert_eq!(page.matches(META).count(), 1);
    let at = page.find(META).expect("the policy");
    assert!(at > page.find("<meta charset=\"utf-8\">").expect("the charset"));
    assert!(at < page.find("<script").expect("a script"));
    assert!(at < page.find("<style").expect("a style"));
}

#[test]
fn the_policy_allows_no_outside_source_and_no_other_inline_code() {
    let all = directives(&page());
    let names: Vec<&str> = all.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "default-src",
            "script-src",
            "style-src",
            "base-uri",
            "form-action",
            "require-trusted-types-for",
            "trusted-types"
        ]
    );
    for name in ["default-src", "base-uri", "form-action", "trusted-types"] {
        assert_eq!(sources(&all, name), BTreeSet::from(["'none'".to_owned()]));
    }
    for name in ["script-src", "style-src"] {
        for source in sources(&all, name) {
            assert!(
                source.starts_with("'sha256-") && source.ends_with("='"),
                "{name} allows {source}"
            );
        }
    }
}

#[test]
fn each_inline_script_and_style_block_matches_a_hash_of_the_policy() {
    let page = page();
    let all = directives(&page);
    let scripts = blocks(&page, "script");
    let styles = blocks(&page, "style");
    // The script of the ground and the main script; the data block has a
    // type, does not run, and needs no hash.
    assert_eq!(scripts.len(), 2);
    assert_eq!(styles.len(), 1);
    let hashes = |texts: &BTreeSet<String>| -> BTreeSet<String> {
        texts.iter().map(|text| hash_source(text)).collect()
    };
    assert_eq!(sources(&all, "script-src"), hashes(&scripts));
    assert_eq!(sources(&all, "style-src"), hashes(&styles));
    assert!(!page.contains('\r'));
}

#[test]
fn the_page_has_no_inline_event_handler() {
    let page = page();
    let lower = page.to_ascii_lowercase();
    for (at, _) in lower.match_indices(" on") {
        let rest = &lower[at + 3..];
        let name: String = rest.chars().take_while(char::is_ascii_lowercase).collect();
        assert!(
            name.is_empty() || !rest[name.len()..].starts_with('='),
            "an inline event handler: on{name}"
        );
    }
}
