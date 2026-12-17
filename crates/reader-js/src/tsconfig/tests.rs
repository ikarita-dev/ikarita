use super::{Configs, split_package};
use crate::support::{bytes, repo};

const FILES: &[(&str, &str)] = &[
    (
        "tsconfig.json",
        r#"{ "files": [], "references": [{ "path": "./tsconfig.node.json" }, { "path": "./tsconfig.app.json" }] }"#,
    ),
    ("tsconfig.node.json", "{}"),
    ("tsconfig.app.json", r#"{ "extends": "./config/base" }"#),
    (
        "config/base.json",
        r#"{ "compilerOptions": { "paths": { "@/*": ["../src/*"] } } }"#,
    ),
    (
        "old/jsconfig.json",
        r#"{ "extends": "./jsconfig.json", "compilerOptions": { "baseUrl": "." } }"#,
    ),
    ("bad/tsconfig.json", "{ nope"),
];

#[test]
fn references_extends_and_a_loop() {
    let repo = repo(FILES);
    let bytes = bytes(FILES);
    let mut configs = Configs::new(&repo, &bytes);
    let config = configs.of("src").expect("a configuration");
    let (paths, base) = config.paths.clone().expect("paths");
    assert_eq!(base, "config");
    assert_eq!(paths.find("@/cart"), Some(vec!["../src/cart".to_owned()]));
    let old = configs.of("old/deep").expect("a configuration");
    assert_eq!(old.base_url.as_deref(), Some("old"));
    let bad = configs.of("bad").expect("a configuration");
    assert!(bad.paths.is_none());
    assert!(configs.unreadable.contains("bad/tsconfig.json"));
}

#[test]
fn a_package_name_has_one_or_two_segments() {
    assert_eq!(split_package("react"), ("react", ""));
    assert_eq!(split_package("react/jsx"), ("react", "jsx"));
    assert_eq!(split_package("@shop/money/types"), ("@shop/money", "types"));
    assert_eq!(split_package("@shop"), ("@shop", ""));
}

#[test]
fn a_chain_of_extends_stops_after_16_files() {
    let mut files: Vec<(String, String)> = (0..17)
        .map(|n| {
            (
                format!("c{n}.json"),
                format!(r#"{{ "extends": "./c{}.json" }}"#, n + 1),
            )
        })
        .collect();
    files.push((
        "c17.json".to_owned(),
        r#"{ "compilerOptions": { "baseUrl": "far" } }"#.to_owned(),
    ));
    files.push((
        "tsconfig.json".to_owned(),
        r#"{ "extends": "./c0.json" }"#.to_owned(),
    ));
    let leaked: &'static [(&'static str, &'static str)] = Box::leak(
        files
            .into_iter()
            .map(|(path, text)| {
                let path: &'static str = Box::leak(path.into_boxed_str());
                let text: &'static str = Box::leak(text.into_boxed_str());
                (path, text)
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    let repo = repo(leaked);
    let bytes = bytes(leaked);
    let mut configs = Configs::new(&repo, &bytes);
    let config = configs.of(".").expect("a configuration");
    assert_eq!(config.base_url, None);
}
