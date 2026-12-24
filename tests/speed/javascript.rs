//! 19e, 21d and 22d, "The speed": trees of 1 000 TypeScript files have
//! their map in the time of the tests of D318.

use crate::count;
use crate::harness::TestRepo;

/// 19e, "Checks with no example": files with 5 imports each.
pub fn write_imports(repo: &TestRepo, all: usize) {
    repo.write(
        "package.json",
        r#"{ "name": "large", "dependencies": { "react": "19" } }"#,
    );
    for n in 0..all {
        let imports: String = (1..=5)
            .map(|k| {
                let to = (n + k * k) % all;
                format!("import {{ f{to} }} from \"../d{}/f{to}\";\n", to % 20)
            })
            .collect();
        repo.write(
            &format!("src/d{}/f{n}.ts", n % 20),
            &format!("// File {n}.\n\n{imports}export const f{n} = 1;\n"),
        );
    }
}

/// 21d, "The speed" (D289): files, each with an import of a package
/// of the catalog and a read of a variable.
pub fn write_packages(repo: &TestRepo, all: usize) {
    repo.write(
        "package.json",
        r#"{ "name": "large", "dependencies": { "stripe": "^14.2.0" } }"#,
    );
    for n in 0..all {
        let to = (n + 1) % all;
        repo.write(
            &format!("src/d{}/f{n}.ts", n % 20),
            &format!(
                "// File {n}.\n\nimport Stripe from \"stripe\";\nimport {{ f{to} }} from \"../d{}/f{to}\";\n\nexport const f{n} = new Stripe(process.env.STRIPE_SECRET_KEY ?? \"\");\n",
                to % 20
            ),
        );
    }
}

/// 22d, "The speed" (D318): files of about 5 KB in a website, each
/// with a constant address, a `fetch` of it and a `fetch` of a path.
pub fn write_addresses(repo: &TestRepo, all: usize) {
    repo.write(
        "package.json",
        r#"{ "name": "large", "dependencies": { "vite": "7" } }"#,
    );
    repo.write(
        "index.html",
        "<script type=\"module\" src=\"/src/d0/f0.ts\"></script>\n",
    );
    let filler: String = (0..110)
        .map(|k| format!("export const value{k} = \"a text of the file {k}\";\n"))
        .collect();
    for n in 0..all {
        let to = (n + 1) % all;
        repo.write(
            &format!("src/d{}/f{n}.ts", n % 20),
            &format!(
                "// File {n}.\n\nimport {{ f{to} }} from \"../d{}/f{to}\";\n\nconst API = \"https://api{n}.acme.dev\";\nexport const f{n} = () => fetch(`${{API}}/items/${{f{to}}}`);\nexport const g{n} = () => fetch(\"/api/items?limit=5\");\n{filler}",
                to % 20
            ),
        );
    }
}

/// The map has each file, and a line for each import of `imports`.
fn check(map: &str, all: usize, imports: usize) {
    assert_eq!(count(map, "\"kind\":\"js-file\""), all, "each file");
    assert_eq!(count(map, "\"import\""), all * imports, "each import");
}

pub fn check_imports(map: &str, all: usize) {
    check(map, all, 5);
}

pub fn check_packages(map: &str, all: usize) {
    check(map, all, 1);
    assert!(map.contains("Stripe"), "the package is a service");
}

pub fn check_addresses(map: &str, all: usize) {
    check(map, all, 1);
    assert!(map.contains("web-address:acme.dev"), "an address");
}
