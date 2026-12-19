//! 19e, 21d and 22d, "The speed": trees of 1 000 TypeScript files have
//! their map in the time of the tests of D318.

use crate::harness::TestRepo;
use crate::{alone, map_in_time};

/// 19e, "Checks with no example": 1 000 files with 5 imports each. The limit
/// only finds work that grows much faster than the files: this is the debug
/// build, on any runner. The goal of 1 second is measured in the release
/// build (19a, "The speed").
#[test]
fn a_thousand_javascript_files_have_their_map_in_time() {
    let _alone = alone();
    let repo = TestRepo::new();
    repo.write(
        "package.json",
        r#"{ "name": "large", "dependencies": { "react": "19" } }"#,
    );
    for n in 0..1_000 {
        let imports: String = (1..=5)
            .map(|k| {
                let to = (n + k * k) % 1_000;
                format!("import {{ f{to} }} from \"../d{}/f{to}\";\n", to % 20)
            })
            .collect();
        repo.write(
            &format!("src/d{}/f{n}.ts", n % 20),
            &format!("// File {n}.\n\n{imports}export const f{n} = 1;\n"),
        );
    }
    repo.commit_all();
    map_in_time(&repo, "javascript");
}

/// 21d, "The speed" (D289): 1 000 files, each with an import of a package
/// of the catalog and a read of a variable, in the time of the test above.
#[test]
fn a_thousand_javascript_files_with_packages_of_the_catalog_have_their_map_in_time() {
    let _alone = alone();
    let repo = TestRepo::new();
    repo.write(
        "package.json",
        r#"{ "name": "large", "dependencies": { "stripe": "^14.2.0" } }"#,
    );
    for n in 0..1_000 {
        let to = (n + 1) % 1_000;
        repo.write(
            &format!("src/d{}/f{n}.ts", n % 20),
            &format!(
                "// File {n}.\n\nimport Stripe from \"stripe\";\nimport {{ f{to} }} from \"../d{}/f{to}\";\n\nexport const f{n} = new Stripe(process.env.STRIPE_SECRET_KEY ?? \"\");\n",
                to % 20
            ),
        );
    }
    repo.commit_all();
    map_in_time(&repo, "javascript with packages");
}

/// 22d, "The speed" (D318): 1 000 files of about 5 KB in a website, each
/// with a constant address, a `fetch` of it and a `fetch` of a path, in
/// the time of the tests above.
#[test]
fn a_thousand_javascript_files_with_addresses_and_path_calls_have_their_map_in_time() {
    let _alone = alone();
    let repo = TestRepo::new();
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
    for n in 0..1_000 {
        let to = (n + 1) % 1_000;
        repo.write(
            &format!("src/d{}/f{n}.ts", n % 20),
            &format!(
                "// File {n}.\n\nimport {{ f{to} }} from \"../d{}/f{to}\";\n\nconst API = \"https://api{n}.acme.dev\";\nexport const f{n} = () => fetch(`${{API}}/items/${{f{to}}}`);\nexport const g{n} = () => fetch(\"/api/items?limit=5\");\n{filler}",
                to % 20
            ),
        );
    }
    repo.commit_all();
    map_in_time(&repo, "javascript with addresses");
}
