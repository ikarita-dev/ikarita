use super::{ROUTES, routes};
use crate::served::mains;

/// Each route fact as `(main, host, line)`, and the line of each entry.
type Read = (Vec<(String, String, Option<u32>)>, Vec<Option<u32>>);

fn read(path: &str, text: &str) -> Read {
    let top = if path.ends_with(".toml") {
        crate::toml::parse(text).expect("valid")
    } else {
        ikarita_jsonc::parse(text).expect("valid")
    };
    let mains = mains(path, &top).expect("mains");
    let (facts, entries) = routes(path, &top, &mains);
    assert!(entries.iter().all(|e| e.text == ROUTES));
    (
        facts
            .into_iter()
            .map(|f| (f.main_path, f.host, f.place.line))
            .collect(),
        entries
            .into_iter()
            .map(|e| e.place.and_then(|p| p.line))
            .collect(),
    )
}

#[test]
fn a_route_as_a_string_an_object_with_a_star_and_in_an_environment() {
    let text = r#"main = "crates/api/build/index.js"
workers_dev = true
routes = [{ pattern = "Shop.Example.com", custom_domain = true }, "*.example.com/*", "api.acme.dev/v1/*"]

[env.staging]
route = { pattern = "staging.acme.dev/*", zone_name = "acme.dev" }
"#;
    let (facts, entries) = read("wrangler.toml", text);
    let main = "crates/api/build/index.js".to_owned();
    assert_eq!(
        facts,
        [
            (main.clone(), "shop.example.com".to_owned(), Some(3)),
            (main.clone(), "api.acme.dev".to_owned(), Some(3)),
            (main, "staging.acme.dev".to_owned(), Some(6)),
        ]
    );
    assert_eq!(entries, [Some(3)]);
}

#[test]
fn no_main_no_fact() {
    let (facts, entries) = read("w/wrangler.jsonc", r#"{ "route": "shop.acme.dev/*" }"#);
    assert!(facts.is_empty());
    assert!(entries.is_empty());
}
