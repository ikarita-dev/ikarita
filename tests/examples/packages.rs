//! The facts of the packages and the variables that each reader gives
//! (21a, "The tests"), on the examples of ticket 25. The core does not
//! use them in these tests.

use std::path::Path;

use ikarita_exec::LanguageRunner;
use ikarita_model::{Facts, PackageFact, Reader, VariableFact};

use super::harness;

/// The facts of one reader on an example.
pub fn facts(example: &str, reader: &dyn Reader) -> Facts {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/examples")
        .join(example)
        .join("repo");
    let copy = harness::tree_of_folder(&repo).expect("the example can be read");
    let runner = LanguageRunner::new(&copy.tree.root).expect("a runner");
    reader
        .read(&copy.tree, &runner)
        .expect("the reader reads the example")
}

/// One package fact as one line.
pub fn package(fact: &PackageFact) -> String {
    let line = fact
        .place
        .line
        .map_or_else(|| "null".to_owned(), |l| l.to_string());
    format!(
        "{} {} {} {} {}:{line} {} {} {} [{}]{}",
        fact.from,
        fact.ecosystem,
        fact.name,
        if fact.declared { "declared" } else { "used" },
        fact.place.path,
        fact.package,
        fact.version.as_deref().unwrap_or("-"),
        fact.manifest,
        fact.variants.join(","),
        fact.schema
            .as_ref()
            .map_or_else(String::new, |s| format!(" schema {s}")),
    )
}

/// One variable fact as one line.
pub fn variable(fact: &VariableFact) -> String {
    let line = fact
        .place
        .line
        .map_or_else(|| "null".to_owned(), |l| l.to_string());
    format!("{} {} {}:{line}", fact.from, fact.name, fact.place.path)
}

/// The entries with a place, as lines.
pub fn entries(facts: &Facts) -> Vec<String> {
    facts
        .not_looked_for
        .iter()
        .map(|entry| match &entry.place {
            Some(place) => format!(
                "{} {}:{}",
                entry.text,
                place.path,
                place
                    .line
                    .map_or_else(|| "null".to_owned(), |l| l.to_string())
            ),
            None => entry.text.clone(),
        })
        .collect()
}

#[test]
fn the_js_reader_gives_the_packages_and_variables_of_services_catalog() {
    let facts = facts("services-catalog", &ikarita_reader_js::JsReader);
    let packages: Vec<String> = facts.packages.iter().map(package).collect();
    assert_eq!(
        packages,
        vec![
            "js-app:web npm @stripe/stripe-js declared web/package.json:7 @stripe/stripe-js ^4.1.0 web/package.json []",
            "js-app:web npm stripe declared web/package.json:9 stripe ^14.2.0 web/package.json []",
            "js-file:web/src/main.ts npm @stripe/stripe-js used web/src/main.ts:2 @stripe/stripe-js ^4.1.0 web/package.json []",
            "js-file:web/src/pay.ts npm stripe used web/src/pay.ts:2 stripe ^14.2.0 web/package.json []",
            "js-file:web/src/track.ts npm posthog-js used web/src/track.ts:2 posthog-js ^1.150.0 web/package.json []",
        ] as Vec<&str>
    );
    let variables: Vec<String> = facts.variables.iter().map(variable).collect();
    assert_eq!(
        variables,
        vec![
            "js-file:web/src/mail.ts SMTP_HOST web/src/mail.ts:4",
            "js-file:web/src/main.ts VITE_STRIPE_PUBLISHABLE_KEY web/src/main.ts:7",
            "js-file:web/src/pay.ts STRIPE_SECRET_KEY web/src/pay.ts:4",
            "js-file:web/src/track.ts VITE_POSTHOG_KEY web/src/track.ts:4",
        ] as Vec<&str>
    );
    let entries = entries(&facts);
    for entry in vec![] as Vec<&str> {
        assert!(entries.iter().any(|e| e == entry), "{entry}");
    }
}

#[test]
fn the_js_reader_gives_the_packages_and_variables_of_variables_forms() {
    let facts = facts("variables-forms", &ikarita_reader_js::JsReader);
    let packages: Vec<String> = facts.packages.iter().map(package).collect();
    assert_eq!(
        packages,
        vec![
            "js-app:web npm stripe declared web/package.json:5 stripe ^14.2.0 web/package.json []",
            "js-file:web/src/pay.ts npm stripe used web/src/pay.ts:2 stripe ^14.2.0 web/package.json []",
        ] as Vec<&str>
    );
    let variables: Vec<String> = facts.variables.iter().map(variable).collect();
    assert_eq!(
        variables,
        vec![
            "js-file:web/src/bun.ts STRIPE_BUN web/src/bun.ts:2",
            "js-file:web/src/deno.ts STRIPE_DENO web/src/deno.ts:2",
            "js-file:web/src/destructure.ts STRIPE_DESTRUCTURED web/src/destructure.ts:2",
            "js-file:web/src/destructure.ts STRIPE_RENAMED web/src/destructure.ts:2",
            "js-file:web/src/meta.ts STRIPE_META web/src/meta.ts:2",
            "js-file:web/src/pay.ts STRIPE_SECRET_KEY web/src/pay.ts:4",
            "js-file:web/src/process.ts STRIPE_PROCESS_DOT web/src/process.ts:2",
            "js-file:web/src/process.ts STRIPE_PROCESS_TEMPLATE web/src/process.ts:4",
            "js-file:web/src/process.ts STRIPE_PROCESS_TEXT web/src/process.ts:3",
            "js-file:web/src/worker.ts STRIPE_WORKER_ENV web/src/worker.ts:3",
            "js-file:web/src/worker.ts STRIPE_WORKER_MEMBER web/src/worker.ts:3",
            "js-file:web/src/worker.ts STRIPE_WORKER_THIS web/src/worker.ts:9",
        ] as Vec<&str>
    );
    let entries = entries(&facts);
    for entry in vec!["environment variables with a name that is not a fixed text web/src/not.ts:3"]
        as Vec<&str>
    {
        assert!(entries.iter().any(|e| e == entry), "{entry}");
    }
}

#[test]
fn the_js_reader_gives_the_packages_and_variables_of_services_prisma() {
    let facts = facts("services-prisma", &ikarita_reader_js::JsReader);
    let packages: Vec<String> = facts.packages.iter().map(package).collect();
    assert_eq!(
        packages,
        vec![
            "js-app:a npm @prisma/client declared a/package.json:1 @prisma/client ^5.18.0 a/package.json [postgresql] schema a/prisma/schema.prisma",
            "js-app:b npm @prisma/client declared b/package.json:1 @prisma/client ^5.18.0 b/package.json []",
            "js-app:c npm pg declared c/package.json:1 pg ^8.12.0 c/package.json []",
            "js-file:a/src/index.ts npm @prisma/client used a/src/index.ts:2 @prisma/client ^5.18.0 a/package.json [postgresql] schema a/prisma/schema.prisma",
            "js-file:b/src/index.ts npm @prisma/client used b/src/index.ts:2 @prisma/client ^5.18.0 b/package.json []",
            "js-file:c/src/index.ts npm pg used c/src/index.ts:2 pg ^8.12.0 c/package.json []",
        ] as Vec<&str>
    );
    let variables: Vec<String> = facts.variables.iter().map(variable).collect();
    assert_eq!(
        variables,
        vec!["js-file:c/src/index.ts DATABASE_URL c/src/index.ts:4",] as Vec<&str>
    );
    let entries = entries(&facts);
    for entry in vec![
        "Prisma schemas with no single provider b/prisma/schema/one.prisma:null",
        "database packages that do not name their engine b/package.json:1",
    ] as Vec<&str>
    {
        assert!(entries.iter().any(|e| e == entry), "{entry}");
    }
}
