use super::{Resolver, Target, file_of};
use crate::apps::find;
use crate::support::{bytes, repo};
use crate::tsconfig::Configs;

const FILES: &[(&str, &str)] = &[
    (
        "package.json",
        r#"{ "name": "shop", "dependencies": { "react": "1", "a": "1" } }"#,
    ),
    ("src/a.ts", ""),
    ("src/b.ts", ""),
    ("src/c/index.ts", ""),
    ("src/types.d.ts", ""),
    ("src/style.css", ""),
    (
        "packages/a/package.json",
        r#"{ "name": "a", "main": "./lib/main.js" }"#,
    ),
    ("packages/a/lib/main.js", ""),
    (
        "packages/x/package.json",
        r#"{ "name": "twin", "main": "i.js" }"#,
    ),
    ("packages/x/i.js", ""),
    (
        "packages/y/package.json",
        r#"{ "name": "twin", "main": "i.js" }"#,
    ),
    ("packages/y/i.js", ""),
];

#[test]
fn each_step_of_the_resolution() {
    let repo = repo(FILES);
    let bytes = bytes(FILES);
    let apps = find(&repo);
    let mut configs = Configs::new(&repo, &bytes);
    let left = |_: &str| false;
    let mut resolver = Resolver::new(&repo, &apps, &mut configs, &left);
    let file = |path: &str| Target::File(path.to_owned());
    assert_eq!(resolver.resolve("src/a.ts", "./b.js"), file("src/b.ts"));
    assert_eq!(resolver.resolve("src/a.ts", "./c"), file("src/c/index.ts"));
    assert_eq!(
        resolver.resolve("src/a.ts", "./types"),
        file("src/types.d.ts")
    );
    assert_eq!(
        resolver.resolve("src/a.ts", "./style.css?inline"),
        Target::Nothing
    );
    assert_eq!(resolver.resolve("src/a.ts", "./gone"), Target::NotHeld);
    assert_eq!(resolver.resolve("src/a.ts", "../../x"), Target::Leaves);
    assert_eq!(resolver.resolve("src/a.ts", "node:fs"), Target::Nothing);
    assert_eq!(resolver.resolve("src/a.ts", "path"), Target::Nothing);
    assert_eq!(
        resolver.resolve("src/a.ts", "react/jsx-runtime"),
        Target::Nothing
    );
    assert_eq!(
        resolver.resolve("src/a.ts", "a"),
        file("packages/a/lib/main.js")
    );
    assert_eq!(resolver.resolve("src/a.ts", "twin"), Target::Twin);
    assert_eq!(
        resolver.resolve("src/a.ts", "host-kit/y"),
        Target::Undeclared("host-kit".to_owned())
    );
    assert_eq!(resolver.resolve("src/a.ts", "/src/b"), file("src/b.ts"));
    assert_eq!(file_of(&repo, "."), None);
}
