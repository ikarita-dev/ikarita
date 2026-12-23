//! The check of the facts of packages, variables and jobs (21a, 21c).

use ikarita_model::{
    AddressFact, Ecosystem, PackageFact, PathCallFact, Place, RouteFact, RunsFact, VariableFact,
};

use super::tests::{RUST, WRANGLER, defect};
use crate::tests::name;

fn package(from: &str, path: &str) -> PackageFact {
    PackageFact {
        from: name(from),
        ecosystem: Ecosystem::Crates,
        name: "sqlx".to_owned(),
        declared: true,
        place: Place::line(path, 4),
        package: "sqlx".to_owned(),
        variants: vec!["postgres".to_owned()],
        version: Some("^0.8".to_owned()),
        manifest: path.to_owned(),
        schema: None,
        by_default: false,
    }
}

#[test]
fn a_package_of_a_part_that_is_not_a_code_part() {
    let message = defect(RUST, |facts| {
        facts.packages.push(package("crate:none", "Cargo.toml"))
    });
    assert_eq!(
        message,
        "the reader rust gave a package of crate:none, which is not a code part"
    );
    let store = defect(WRANGLER, |facts| {
        facts.packages.push(package("d1:db", "wrangler.toml"))
    });
    assert!(store.contains("d1:db"), "{store}");
}

#[test]
fn a_package_or_a_variable_at_a_path_that_is_not_in_the_list() {
    let message = defect(RUST, |facts| {
        facts.packages.push(package("crate:a", "nowhere.toml"))
    });
    assert!(message.contains("nowhere.toml"), "{message}");
    let message = defect(RUST, |facts| {
        facts.variables.push(VariableFact {
            from: name("module:a::a"),
            name: "DATABASE_URL".to_owned(),
            place: Place::line("src/none.rs", 2),
        });
    });
    assert!(message.contains("src/none.rs"), "{message}");
}

#[test]
fn a_variable_of_a_part_that_is_not_a_code_part() {
    let message = defect(RUST, |facts| {
        facts.variables.push(VariableFact {
            from: name("crate:none"),
            name: "DATABASE_URL".to_owned(),
            place: Place::line("src/a.rs", 2),
        });
    });
    assert!(message.contains("a variable of crate:none"), "{message}");
}

#[test]
fn the_job_of_runs_is_a_job_of_the_reader() {
    let message = defect(WRANGLER, |facts| {
        facts.runs.push(RunsFact {
            job: name("d1:db"),
            main: "src/index.ts".to_owned(),
            handler: "scheduled".to_owned(),
            place: Place::line("wrangler.toml", 1),
        });
    });
    assert!(message.contains("d1:db"), "{message}");
}

#[test]
fn an_address_or_a_path_call_of_a_part_that_is_not_a_code_part() {
    let message = defect(RUST, |facts| {
        facts.addresses.push(AddressFact {
            from: name("crate:none"),
            host: "api.acme.dev".to_owned(),
            request: true,
            variable: None,
            place: Place::line("src/a.rs", 2),
        });
    });
    assert!(message.contains("an address of crate:none"), "{message}");
    let message = defect(RUST, |facts| {
        facts.path_calls.push(PathCallFact {
            from: name("module:a::a"),
            path: "/api".to_owned(),
            open: false,
            method: None,
            place: Place::line("src/none.rs", 2),
        });
    });
    assert!(message.contains("src/none.rs"), "{message}");
    let message = defect(WRANGLER, |facts| {
        facts.routes.push(RouteFact {
            main_path: "src/index.ts".to_owned(),
            host: "shop.acme.dev".to_owned(),
            place: Place::line("none.toml", 2),
        });
    });
    assert!(message.contains("none.toml"), "{message}");
}
