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
            .map_or_else(String::new, |s| match s.line {
                Some(line) => format!(" schema {}:{line}", s.path),
                None => format!(" schema {}", s.path),
            }),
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
            "js-app:web npm nodemailer declared web/package.json:8 nodemailer ^6.9.14 web/package.json []",
            "js-app:web npm stripe declared web/package.json:9 stripe ^14.2.0 web/package.json []",
            "js-file:web/src/mail.ts npm nodemailer used web/src/mail.ts:2 nodemailer ^6.9.14 web/package.json []",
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

#[test]
fn the_rust_reader_gives_the_packages_and_variables_of_services_catalog() {
    let facts = facts("services-catalog", &ikarita_reader_rust::RustReader);
    let packages: Vec<String> = facts.packages.iter().map(package).collect();
    assert_eq!(
        packages,
        vec![
            "crate:api crates async-stripe declared crates/api/Cargo.toml:8 async-stripe ^0.39 crates/api/Cargo.toml [runtime-tokio-hyper]",
            "crate:api crates sqlx declared crates/api/Cargo.toml:10 sqlx ^0.8 crates/api/Cargo.toml [postgres,runtime-tokio]",
            "module:api::billing crates async-stripe used crates/api/src/billing.rs:3 async-stripe ^0.39 crates/api/Cargo.toml [runtime-tokio-hyper]",
            "module:api::db crates sqlx used crates/api/src/db.rs:6 sqlx ^0.8 crates/api/Cargo.toml [postgres,runtime-tokio]",
        ] as Vec<&str>
    );
    let variables: Vec<String> = facts.variables.iter().map(variable).collect();
    assert_eq!(
        variables,
        vec![
            "crate:api STRIPE_WEBHOOK_SECRET crates/api/src/lib.rs:8",
            "module:api::billing STRIPE_SECRET_KEY crates/api/src/billing.rs:7",
            "module:api::db DATABASE_URL crates/api/src/db.rs:7",
        ] as Vec<&str>
    );
    let entries = entries(&facts);
    for entry in vec![] as Vec<&str> {
        assert!(entries.iter().any(|e| e == entry), "{entry}");
    }
}

#[test]
fn the_rust_reader_gives_the_packages_and_variables_of_variables_forms() {
    let facts = facts("variables-forms", &ikarita_reader_rust::RustReader);
    let packages: Vec<String> = facts.packages.iter().map(package).collect();
    assert_eq!(
        packages,
        vec![
            "crate:forms crates async-stripe declared rust/Cargo.toml:8 async-stripe ^0.39 rust/Cargo.toml []",
            "module:forms::billing crates async-stripe used rust/src/billing.rs:4 async-stripe ^0.39 rust/Cargo.toml []",
        ] as Vec<&str>
    );
    let variables: Vec<String> = facts.variables.iter().map(variable).collect();
    assert_eq!(
        variables,
        vec![
            "module:forms::billing STRIPE_SECRET_KEY rust/src/billing.rs:5",
            "module:forms::forms STRIPE_RUST_DOTENVY rust/src/forms.rs:9",
            "module:forms::forms STRIPE_RUST_ENV_MACRO rust/src/forms.rs:10",
            "module:forms::forms STRIPE_RUST_OPTION_ENV rust/src/forms.rs:11",
            "module:forms::forms STRIPE_RUST_SECRET rust/src/forms.rs:12",
            "module:forms::forms STRIPE_RUST_VAR rust/src/forms.rs:7",
            "module:forms::forms STRIPE_RUST_VAR_OS rust/src/forms.rs:8",
            "module:forms::forms STRIPE_RUST_WORKER_VAR rust/src/forms.rs:13",
        ] as Vec<&str>
    );
    let entries = entries(&facts);
    for entry in vec![
        "environment variables with a name that is not a fixed text rust/src/not.rs:7",
        "worker::Router routes that are not in one chain from Router::new",
    ] as Vec<&str>
    {
        assert!(entries.iter().any(|e| e == entry), "{entry}");
    }
}

#[test]
fn the_rust_reader_gives_the_packages_and_variables_of_services_no_engine() {
    let facts = facts("services-no-engine", &ikarita_reader_rust::RustReader);
    let packages: Vec<String> = facts.packages.iter().map(package).collect();
    assert_eq!(
        packages,
        vec![
            "crate:both crates sqlx used crates/both/src/lib.rs:4 sqlx ^0.8 crates/both/Cargo.toml [postgres,runtime-tokio,sqlite]",
            "crate:both crates sqlx declared crates/both/Cargo.toml:8 sqlx ^0.8 crates/both/Cargo.toml [postgres,runtime-tokio,sqlite]",
            "crate:plain crates sqlx used crates/plain/src/lib.rs:4 sqlx ^0.8 crates/plain/Cargo.toml [runtime-tokio]",
            "crate:plain crates sqlx declared crates/plain/Cargo.toml:8 sqlx ^0.8 crates/plain/Cargo.toml [runtime-tokio]",
        ] as Vec<&str>
    );
    let variables: Vec<String> = facts.variables.iter().map(variable).collect();
    assert_eq!(variables, vec![] as Vec<&str>);
    let entries = entries(&facts);
    for entry in vec!["database packages that do not name their engine crates/plain/Cargo.toml:8"]
        as Vec<&str>
    {
        assert!(entries.iter().any(|e| e == entry), "{entry}");
    }
}

#[test]
fn the_rust_reader_gives_the_packages_and_variables_of_rust_workspace() {
    let facts = facts("rust-workspace", &ikarita_reader_rust::RustReader);
    let packages: Vec<String> = facts.packages.iter().map(package).collect();
    assert_eq!(
        packages,
        vec![
            "crate:shop-api crates rusqlite declared crates/shop-api/Cargo.toml:15 rusqlite ^0.31 crates/shop-api/Cargo.toml []",
            "crate:shop-api crates sqlx declared crates/shop-api/Cargo.toml:11 sqlx ^0.8 crates/shop-api/Cargo.toml []",
        ] as Vec<&str>
    );
    let variables: Vec<String> = facts.variables.iter().map(variable).collect();
    assert_eq!(variables, vec![] as Vec<&str>);
    let entries = entries(&facts);
    for entry in vec![
        "Cargo packages under a workspace that does not include them tools/shop-orphan/Cargo.toml:null",
        "database packages that do not name their engine crates/shop-api/Cargo.toml:11",
    ] as Vec<&str>
    {
        assert!(entries.iter().any(|e| e == entry), "{entry}");
    }
}

#[test]
fn the_go_reader_gives_the_packages_and_variables_of_services_catalog() {
    let facts = facts("services-catalog", &ikarita_reader_go::GoReader);
    let packages: Vec<String> = facts.packages.iter().map(package).collect();
    assert_eq!(
        packages,
        vec![
            "go-package:tools/mailer/send go github.com/sendgrid/sendgrid-go used tools/mailer/send/send.go:7 github.com/sendgrid/sendgrid-go v3.16.0+incompatible tools/mailer/go.mod []",
        ] as Vec<&str>
    );
    let variables: Vec<String> = facts.variables.iter().map(variable).collect();
    assert_eq!(
        variables,
        vec!["go-package:tools/mailer/send SENDGRID_API_KEY tools/mailer/send/send.go:12",]
            as Vec<&str>
    );
    let entries = entries(&facts);
    for entry in vec![] as Vec<&str> {
        assert!(entries.iter().any(|e| e == entry), "{entry}");
    }
}

#[test]
fn the_go_reader_gives_the_packages_and_variables_of_variables_forms() {
    let facts = facts("variables-forms", &ikarita_reader_go::GoReader);
    let packages: Vec<String> = facts.packages.iter().map(package).collect();
    assert_eq!(
        packages,
        vec![
            "go-package:go/report go github.com/stripe/stripe-go/v82/customer used go/report/report.go:7 github.com/stripe/stripe-go/v82 v82.1.0 go/go.mod []",
        ] as Vec<&str>
    );
    let variables: Vec<String> = facts.variables.iter().map(variable).collect();
    assert_eq!(
        variables,
        vec![
            "go-package:go/report STRIPE_GO_GETENV go/report/report.go:12",
            "go-package:go/report STRIPE_GO_LOOKUP go/report/report.go:13",
        ] as Vec<&str>
    );
    let entries = entries(&facts);
    for entry in
        vec!["environment variables with a name that is not a fixed text go/report/report.go:15"]
            as Vec<&str>
    {
        assert!(entries.iter().any(|e| e == entry), "{entry}");
    }
}
