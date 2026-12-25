use super::catalog as catalog_table;
use super::*;

fn small(packages: &'static str) -> Catalog {
    let targets = "\
# a comment
stripe     | outside | Stripe     | payment service     | STRIPE_
postgresql | data    | PostgreSQL | PostgreSQL database | DATABASE_URL PG
sqlite     | data    | SQLite     | SQLite database     | -
sentry     | outside | Sentry     | error tracking      | SENTRY_
";
    Catalog::parse(targets, packages, "").unwrap()
}

const PACKAGES: &str = "\
crates | async-stripe | -        | stripe | stripe
crates | sqlx         | postgres | -      | postgresql
crates | sqlx         | sqlite   | -      | sqlite
crates | sqlx         | -        | -      | -
go     | github.com/stripe/stripe-go | - | - | stripe
npm    | @prisma/client      | postgresql | - | postgresql
npm    | @prisma/client      | -          | - | -
npm    | @sentry             | -          | - | sentry
npm    | drizzle-orm/pg-core | -          | - | postgresql
npm    | stripe              | -          | - | stripe
";

fn targets_of(
    catalog: &Catalog,
    ecosystem: Ecosystem,
    name: &str,
    variants: &[&str],
) -> Vec<Option<&'static str>> {
    let variants: Vec<String> = variants.iter().map(|v| (*v).to_owned()).collect();
    catalog
        .matches(ecosystem, name, &variants)
        .iter()
        .map(|row| row.target)
        .collect()
}

#[test]
fn the_files_of_the_crate_parse_and_pass_each_check() {
    let catalog = Catalog::parse(TARGETS, PACKAGES_FILE, HOSTS_FILE).unwrap();
    assert_eq!(catalog.check(), Vec::<String>::new());
    assert!(std::ptr::eq(catalog_table(), catalog_table()));
}

/// The golden counts: a change of the catalog is a visible change of this
/// test (21b, "The tests").
#[test]
fn the_first_catalog_has_its_counts() {
    let catalog = catalog_table();
    let outside = catalog
        .targets()
        .iter()
        .filter(|t| t.role == Role::Outside)
        .count();
    let data = catalog
        .targets()
        .iter()
        .filter(|t| t.role == Role::Data)
        .count();
    assert_eq!((outside, data), (63, 19));
    let none = catalog
        .packages()
        .iter()
        .filter(|p| p.target.is_none())
        .count();
    assert_eq!((catalog.packages().len(), none), (515, 16));
    let never = catalog
        .hosts()
        .iter()
        .filter(|h| h.target.is_none())
        .count();
    assert_eq!((catalog.hosts().len(), never), (115, 14));
}

#[test]
fn an_exact_name_and_a_subpath_match() {
    let catalog = small(PACKAGES);
    assert_eq!(
        targets_of(&catalog, Ecosystem::Npm, "stripe", &[]),
        [Some("stripe")]
    );
    assert_eq!(
        targets_of(&catalog, Ecosystem::Npm, "stripe/lib/x", &[]),
        [Some("stripe")]
    );
    assert!(targets_of(&catalog, Ecosystem::Npm, "stripe-x", &[]).is_empty());
    assert!(targets_of(&catalog, Ecosystem::Crates, "stripe", &[]).is_empty());
}

#[test]
fn a_scope_matches_each_package_of_the_scope() {
    let catalog = small(PACKAGES);
    assert_eq!(
        targets_of(&catalog, Ecosystem::Npm, "@sentry/node", &[]),
        [Some("sentry")]
    );
    assert!(targets_of(&catalog, Ecosystem::Npm, "@sentryx/node", &[]).is_empty());
}

#[test]
fn a_subpath_row_needs_the_subpath() {
    let catalog = small(PACKAGES);
    assert_eq!(
        targets_of(&catalog, Ecosystem::Npm, "drizzle-orm/pg-core", &[]),
        [Some("postgresql")]
    );
    assert!(targets_of(&catalog, Ecosystem::Npm, "drizzle-orm", &[]).is_empty());
    assert!(!catalog.names(Ecosystem::Npm, "drizzle-orm"));
    assert!(catalog.names(Ecosystem::Npm, "drizzle-orm/pg-core"));
}

#[test]
fn a_go_family_matches_a_major_version_and_a_package() {
    let catalog = small(PACKAGES);
    assert_eq!(
        targets_of(
            &catalog,
            Ecosystem::Go,
            "github.com/stripe/stripe-go/v82/customer",
            &[]
        ),
        [Some("stripe")]
    );
}

#[test]
fn a_variant_wins_over_the_row_with_no_variant() {
    let catalog = small(PACKAGES);
    assert_eq!(
        targets_of(
            &catalog,
            Ecosystem::Crates,
            "sqlx",
            &["postgres", "runtime-tokio"]
        ),
        [Some("postgresql")]
    );
    assert_eq!(
        targets_of(&catalog, Ecosystem::Crates, "sqlx", &["runtime-tokio"]),
        [None]
    );
    assert_eq!(
        targets_of(&catalog, Ecosystem::Npm, "@prisma/client", &["postgresql"]),
        [Some("postgresql")]
    );
    assert_eq!(
        targets_of(&catalog, Ecosystem::Npm, "@prisma/client", &[]),
        [None]
    );
}

#[test]
fn two_variants_give_two_rows() {
    let catalog = small(PACKAGES);
    assert_eq!(
        targets_of(&catalog, Ecosystem::Crates, "sqlx", &["sqlite", "postgres"]),
        [Some("postgresql"), Some("sqlite")]
    );
}

#[test]
fn the_longest_row_wins() {
    let packages = "\
npm | @aws-sdk          | - | - | stripe
npm | @aws-sdk/client-s3 | - | - | sentry
";
    let catalog = small(packages);
    assert_eq!(
        targets_of(&catalog, Ecosystem::Npm, "@aws-sdk/client-s3", &[]),
        [Some("sentry")]
    );
    assert_eq!(
        targets_of(&catalog, Ecosystem::Npm, "@aws-sdk/client-sqs", &[]),
        [Some("stripe")]
    );
}

#[test]
fn the_lib_of_a_crate() {
    let catalog = small(PACKAGES);
    assert_eq!(catalog.lib("async-stripe"), Some("stripe"));
    assert_eq!(catalog.lib("sqlx"), None);
    assert_eq!(catalog_table().lib("rust-s3"), Some("s3"));
}

#[test]
fn the_prefixes_of_a_target() {
    let catalog = small(PACKAGES);
    let postgresql = catalog.target("postgresql").unwrap();
    assert_eq!(postgresql.prefixes, ["DATABASE_URL", "PG"]);
    assert!(postgresql.has_prefix_of("PGHOST"));
    assert!(postgresql.has_prefix_of("DATABASE_URL_UNPOOLED"));
    assert!(!postgresql.has_prefix_of("STRIPE_KEY"));
    assert!(catalog.target("sqlite").unwrap().prefixes.is_empty());
}

fn problems(targets: &'static str, packages: &'static str) -> Vec<String> {
    match Catalog::parse(targets, packages, "") {
        Ok(catalog) => catalog.check(),
        Err(error) => vec![error.to_string()],
    }
}

const ONE_TARGET: &str = "stripe | outside | Stripe | payment service | STRIPE_\n";

#[test]
fn each_form_of_a_field_is_checked() {
    let one = "npm | stripe | - | - | stripe\n";
    assert_eq!(problems(ONE_TARGET, one), Vec::<String>::new());
    assert_eq!(
        problems("stripe | outside | Stripe | payment service\n", one),
        ["targets.txt line 1: a row has 4 fields, not 5"]
    );
    assert_eq!(
        problems("Stripe | outside | Stripe | payment service | -\n", one),
        ["targets.txt line 1: the id \"Stripe\" is not lowercase letters, digits and `-`"]
    );
    assert_eq!(
        problems("stripe | app | Stripe | payment service | -\n", one),
        ["targets.txt line 1: the role \"app\" is not `outside` or `data`"]
    );
    assert_eq!(
        problems("stripe | outside | Stripe | money service | -\n", one),
        ["targets.txt: the word \"money service\" of stripe is not in the list of 21b"]
    );
    assert_eq!(
        problems(
            "stripe | outside | Stripe | payment service | stripe_\n",
            one
        ),
        ["targets.txt line 1: the prefix \"stripe_\" is not capitals, digits and `_`"]
    );
    assert_eq!(
        problems(ONE_TARGET, "pip | stripe | - | - | stripe\n"),
        [
            "packages.txt line 1: the ecosystem \"pip\" is not `npm`, `crates`, `go`, `rubygems`, `packagist` or `pypi`"
        ]
    );
}

#[test]
fn the_rules_between_the_rows_are_checked() {
    let two = "stripe | outside | Stripe | payment service | -\nstripe | outside | Stripe | payment service | -\n";
    assert_eq!(
        problems(two, "npm | stripe | - | - | stripe\n"),
        ["targets.txt: the id stripe is on two rows"]
    );
    assert_eq!(
        problems(ONE_TARGET, "npm | stripe | - | - | paypal\n"),
        [
            "packages.txt: the target paypal of npm stripe is not an id of targets.txt",
            "targets.txt: the target stripe has no package row and no host row",
        ]
    );
    assert_eq!(
        problems(
            ONE_TARGET,
            "npm | stripe | - | - | stripe\nnpm | @stripe/stripe-js | - | - | stripe\n"
        ),
        ["packages.txt: the row of npm @stripe/stripe-js is out of order"]
    );
    assert_eq!(
        problems(
            ONE_TARGET,
            "npm | stripe | - | - | stripe\nnpm | stripe | a | - | stripe\n"
        ),
        ["packages.txt: the row of npm stripe is out of order"]
    );
    assert_eq!(
        problems(ONE_TARGET, "npm | @cloudflare/workers | - | - | stripe\n"),
        ["packages.txt: npm @cloudflare/workers reaches a data store of Cloudflare"]
    );
}

#[test]
fn a_data_target_has_the_word_of_its_name() {
    let targets = "sqlite | data | SQLite | MySQL database | -\n";
    assert_eq!(
        problems(targets, "npm | sqlite3 | - | - | sqlite\n"),
        ["targets.txt: the word \"MySQL database\" of sqlite is not in the list of 21b"]
    );
}

#[test]
fn a_gem_is_called_by_its_constant() {
    let catalog = catalog_table();
    let libs = catalog.libs(Ecosystem::Rubygems);
    assert!(libs.contains(&("Stripe", "stripe")));
    assert!(libs.contains(&("Aws::S3", "aws-sdk-s3")));
    assert!(libs.contains(&("ActiveRecord::Base", "activerecord")));
    let found = targets_of(
        catalog,
        Ecosystem::Rubygems,
        "activerecord",
        &["postgresql"],
    );
    assert_eq!(found, [Some("postgresql")]);
    let found = targets_of(catalog, Ecosystem::Rubygems, "activerecord", &[]);
    assert_eq!(found, [None]);
    let found = targets_of(catalog, Ecosystem::Rubygems, "sidekiq", &[]);
    assert_eq!(found, [Some("redis")]);
    let found = targets_of(catalog, Ecosystem::Rubygems, "omniauth-google-oauth2", &[]);
    assert_eq!(found, [Some("google-sign-in")]);
    assert_eq!(
        problems(ONE_TARGET, "rubygems | stripe | - | - | stripe\n"),
        ["packages.txt: the row of rubygems stripe has no lib, the constant of the gem"]
    );
}
