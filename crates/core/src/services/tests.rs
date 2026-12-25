//! The catalog join on small facts (21a, "The tests").

use ikarita_model::{
    Ecosystem, Fact, FactKind, FactName, Facts, PackageFact, PartSharedName, Place, ReaderId, Role,
    SharedNameType, VariableFact,
};

use super::catalog_join;
use crate::run::ReaderFacts;
use crate::tests::name;

fn npm(from: &str, package: &str, declared: bool, path: &str, line: u32) -> PackageFact {
    PackageFact {
        from: name(from),
        ecosystem: Ecosystem::Npm,
        name: package.to_owned(),
        declared,
        place: Place::line(path, line),
        package: package.to_owned(),
        variants: Vec::new(),
        version: Some("^14.2.0".to_owned()),
        manifest: "web/package.json".to_owned(),
        schema: None,
        by_default: false,
    }
}

fn variable(from: &str, text: &str, path: &str) -> VariableFact {
    VariableFact {
        from: name(from),
        name: text.to_owned(),
        place: Place::line(path, 3),
    }
}

fn reader(
    reader: ReaderId,
    packages: Vec<PackageFact>,
    variables: Vec<VariableFact>,
) -> ReaderFacts {
    ReaderFacts {
        reader,
        facts: Facts {
            packages,
            variables,
            ..Facts::default()
        },
    }
}

fn facts(list: &[(FactName, &str)]) -> Vec<Fact> {
    list.iter()
        .map(|(name, value)| Fact {
            name: *name,
            value: (*value).to_owned(),
        })
        .collect()
}

#[test]
fn two_packages_of_one_service_and_two_ecosystems_give_one_part() {
    let mut go = npm(
        "go-package:pay",
        "github.com/stripe/stripe-go/v82/customer",
        false,
        "pay/pay.go",
        4,
    );
    go.ecosystem = Ecosystem::Go;
    go.package = "github.com/stripe/stripe-go/v82".to_owned();
    go.version = Some("v82.1.0".to_owned());
    go.manifest = "go.mod".to_owned();
    let all = [
        reader(ReaderId::Go, vec![go], Vec::new()),
        reader(
            ReaderId::Js,
            vec![
                npm("npm-package:web", "stripe", true, "web/package.json", 5),
                npm(
                    "npm-package:web",
                    "@stripe/stripe-js",
                    true,
                    "web/package.json",
                    4,
                ),
            ],
            Vec::new(),
        ),
    ];
    let (parts, uses) = catalog_join(&all, &[]);
    assert_eq!(parts.len(), 1);
    let part = &parts[0];
    assert_eq!(part.name, name("service:stripe"));
    assert_eq!(
        (
            part.kind.as_str(),
            part.role,
            part.word.as_str(),
            part.label.as_str()
        ),
        ("service", Role::Outside, "payment service", "Stripe")
    );
    assert_eq!(part.parent, None);
    assert_eq!(uses.len(), 3);
    assert!(
        uses.iter()
            .all(|item| item.fact == FactKind::Package && item.to == part.name)
    );
    let named: Vec<Option<&str>> = uses.iter().map(|item| item.name.as_deref()).collect();
    assert!(named.contains(&Some("github.com/stripe/stripe-go/v82/customer")));
    assert_eq!(
        part.facts,
        facts(&[
            (
                FactName::Package,
                "@stripe/stripe-js ^14.2.0 in web/package.json"
            ),
            (
                FactName::Package,
                "github.com/stripe/stripe-go/v82 v82.1.0 in go.mod"
            ),
            (FactName::Package, "stripe ^14.2.0 in web/package.json"),
        ])
    );
}

#[test]
fn a_fact_with_no_row_or_with_no_engine_gives_nothing() {
    let mut sqlx = npm("crate:api", "sqlx", true, "Cargo.toml", 8);
    sqlx.ecosystem = Ecosystem::Crates;
    let all = [reader(
        ReaderId::Rust,
        vec![
            sqlx,
            npm("npm-package:web", "left-pad", true, "web/package.json", 2),
        ],
        Vec::new(),
    )];
    assert_eq!(catalog_join(&all, &[]), (Vec::new(), Vec::new()));
}

#[test]
fn the_code_is_the_first_declared_fact_else_the_first_used_fact() {
    let used = npm("module:web/src/pay", "stripe", false, "web/src/pay.ts", 1);
    let declared = npm("npm-package:web", "stripe", true, "web/package.json", 9);
    let all = [reader(
        ReaderId::Js,
        vec![used.clone(), declared],
        Vec::new(),
    )];
    assert_eq!(
        catalog_join(&all, &[]).0[0].code,
        Place::line("web/package.json", 9)
    );
    let all = [reader(ReaderId::Js, vec![used], Vec::new())];
    assert_eq!(
        catalog_join(&all, &[]).0[0].code,
        Place::line("web/src/pay.ts", 1)
    );
}

#[test]
fn a_database_has_its_feature_and_its_schema_in_its_facts() {
    let mut sqlx = npm("crate:api", "sqlx", true, "crates/api/Cargo.toml", 8);
    sqlx.ecosystem = Ecosystem::Crates;
    sqlx.variants = vec!["postgres".to_owned(), "runtime-tokio".to_owned()];
    sqlx.version = Some("^0.8".to_owned());
    sqlx.manifest = "crates/api/Cargo.toml".to_owned();
    let mut prisma = npm(
        "module:web/src/db",
        "@prisma/client",
        false,
        "web/src/db.ts",
        1,
    );
    prisma.variants = vec!["postgresql".to_owned()];
    prisma.version = None;
    prisma.schema = Some(Place::file("web/prisma/schema.prisma"));
    let all = [
        reader(ReaderId::Js, vec![prisma], Vec::new()),
        reader(ReaderId::Rust, vec![sqlx], Vec::new()),
    ];
    let (parts, _) = catalog_join(&all, &[]);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].name, name("database:postgresql"));
    assert_eq!(
        (parts[0].kind.as_str(), parts[0].role),
        ("database", Role::Data)
    );
    assert_eq!(
        parts[0].facts,
        facts(&[
            (FactName::Package, "@prisma/client in web/package.json"),
            (
                FactName::Package,
                "sqlx ^0.8 (feature postgres) in crates/api/Cargo.toml"
            ),
            (FactName::Schema, "web/prisma/schema.prisma"),
        ])
    );
}

#[test]
fn the_variables_of_a_service_match_its_prefix_never_repeat_and_are_never_a_binding() {
    let used = npm("module:web/src/pay", "stripe", false, "web/src/pay.ts", 1);
    let variables = vec![
        variable("module:web/src/pay", "STRIPE_KEY", "web/src/pay.ts"),
        variable("module:web/src/pay", "PRICE_ID", "web/src/pay.ts"),
        variable("module:web/src/pay", "STRIPE_DB", "web/src/pay.ts"),
        variable("module:web/src/other", "STRIPE_KEY", "web/src/other.ts"),
        variable(
            "module:web/src/other",
            "STRIPE_WEBHOOK_SECRET",
            "web/src/other.ts",
        ),
        variable("module:web/src/other", "OPENAI_API_KEY", "web/src/other.ts"),
    ];
    let mut store = ReaderFacts {
        reader: ReaderId::Wrangler,
        facts: Facts::default(),
    };
    let mut d1 = crate::tests::part("d1:db", &crate::tests::kinds::D1, "wrangler.toml");
    d1.shared_names.push(PartSharedName {
        name_type: SharedNameType::Binding,
        kind: d1.kind.clone(),
        name: "STRIPE_DB".to_owned(),
        place: Place::line("wrangler.toml", 1),
    });
    store.facts.parts.push(d1);
    let all = [reader(ReaderId::Js, vec![used], variables), store];
    let (parts, _) = catalog_join(&all, &[]);
    // `PRICE_ID` is read by the same file, but it has no prefix of
    // Stripe: it is not a fact of the service (D323).
    assert_eq!(
        parts[0].facts,
        facts(&[
            (FactName::Package, "stripe ^14.2.0 in web/package.json"),
            (FactName::Variable, "STRIPE_KEY"),
            (FactName::VariableByName, "STRIPE_WEBHOOK_SECRET"),
        ])
    );
}

/// One fact for each package and manifest: the declaration with its
/// version, not the bare use (D438).
#[test]
fn a_package_has_one_fact_for_each_manifest() {
    let mut facts: std::collections::BTreeSet<Fact> = [
        "stripe in Gemfile",
        "stripe ~> 12.0 in Gemfile",
        "pg in Gemfile",
        "@twilio/voice-sdk ^2.12.2 in package.json",
        "twilio-ruby in admin/Gemfile",
    ]
    .into_iter()
    .map(|value| Fact {
        name: FactName::Package,
        value: value.to_owned(),
    })
    .collect();
    super::without_bare_packages(&mut facts);
    let values: Vec<&str> = facts.iter().map(|fact| fact.value.as_str()).collect();
    assert_eq!(
        values,
        [
            "@twilio/voice-sdk ^2.12.2 in package.json",
            "pg in Gemfile",
            "stripe ~> 12.0 in Gemfile",
            "twilio-ruby in admin/Gemfile"
        ]
    );
}
