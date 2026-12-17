use crate::catalog::{Catalog, catalog};
use crate::values::Role;

const TARGETS: &str = "\
stripe   | outside | Stripe   | payment service | STRIPE_
supabase | outside | Supabase | backend service | SUPABASE_
qstash   | outside | QStash   | queue service   | QSTASH_
redis    | data    | Redis    | Redis database  | REDIS_ UPSTASH_REDIS_
";

/// Each target but `stripe` has a package row.
const PACKAGES: &str = "\
npm | @supabase/supabase-js | - | - | supabase
npm | @upstash/qstash       | - | - | qstash
npm | @upstash/redis        | - | - | redis
";

fn small(hosts: &'static str) -> Catalog {
    Catalog::parse(TARGETS, PACKAGES, hosts).unwrap()
}

fn problems(hosts: &'static str) -> Vec<String> {
    match Catalog::parse(TARGETS, PACKAGES, hosts) {
        Ok(catalog) => catalog.check(),
        Err(error) => vec![error.to_string()],
    }
}

fn target<'a>(catalog: &'a Catalog, host: &str) -> Option<Option<&'a str>> {
    catalog.host(host).map(|row| row.target)
}

#[test]
fn the_match_of_the_examples_of_22b() {
    let catalog = catalog();
    assert_eq!(target(catalog, "qstash.upstash.io"), Some(Some("qstash")));
    assert_eq!(target(catalog, "eu1-x.upstash.io"), Some(Some("redis")));
    assert_eq!(
        target(catalog, "generativelanguage.googleapis.com"),
        Some(Some("google-gemini"))
    );
    assert_eq!(
        target(catalog, "people.googleapis.com"),
        Some(Some("google"))
    );
    assert_eq!(target(catalog, "api.us.auth0.com"), Some(Some("auth0")));
    assert_eq!(target(catalog, "acme.auth0.com"), Some(Some("auth0")));
    assert_eq!(
        target(catalog, "email.eu-west-1.amazonaws.com"),
        Some(Some("amazon-ses"))
    );
    assert_eq!(
        target(catalog, "bucket.s3.eu-west-1.amazonaws.com"),
        Some(Some("s3"))
    );
    assert_eq!(target(catalog, "www.w3.org"), Some(None));
    assert_eq!(target(catalog, "stripe.com"), None);
    assert_eq!(target(catalog, "slack.com"), None);
}

#[test]
fn a_star_is_exactly_one_label() {
    let catalog = small("*.supabase.co | supabase\n");
    assert_eq!(target(&catalog, "abc.supabase.co"), Some(Some("supabase")));
    assert_eq!(target(&catalog, "supabase.co"), None);
    assert_eq!(target(&catalog, "a.b.supabase.co"), None);
    assert_eq!(target(&catalog, "evilsupabase.co"), None);
}

#[test]
fn more_literal_labels_win_and_then_the_first_row() {
    let catalog = small(
        "qstash.upstash.io | qstash\n*.upstash.io | redis\nx.*.io | stripe\n*.upstash.io | supabase\n",
    );
    assert_eq!(target(&catalog, "qstash.upstash.io"), Some(Some("qstash")));
    assert_eq!(target(&catalog, "db.upstash.io"), Some(Some("redis")));
    assert_eq!(target(&catalog, "x.upstash.io"), Some(Some("redis")));
}

#[test]
fn each_form_of_a_host_row_is_checked() {
    assert_eq!(problems("api.stripe.com | stripe\n"), Vec::<String>::new());
    assert_eq!(
        problems("api.stripe.com\n"),
        ["hosts.txt line 1: a row has 1 fields, not 2"]
    );
    for bad in [
        "API.stripe.com",
        "*.com",
        "stripe.*",
        "api..com",
        "a_b.stripe.com",
        "*.*",
    ] {
        let text: &'static str = Box::leak(format!("{bad} | stripe\n").into_boxed_str());
        assert_eq!(
            problems(text),
            [format!(
                "hosts.txt line 1: the host {bad:?} is not lowercase labels with at most a `*` for a label"
            )],
            "{bad}"
        );
    }
    assert_eq!(
        problems("api.stripe.com | Stripe\n"),
        ["hosts.txt line 1: the target \"Stripe\" is not an id or `-`"]
    );
}

#[test]
fn the_rules_between_the_host_rows_are_checked() {
    assert_eq!(
        problems("api.stripe.com | paypal\n"),
        [
            "hosts.txt: the target paypal of api.stripe.com is not an id of targets.txt",
            "targets.txt: the target stripe has no package row and no host row",
        ]
    );
    assert_eq!(
        problems("www.w3.org | -\napi.stripe.com | stripe\n"),
        ["hosts.txt: the row of api.stripe.com is out of order"]
    );
    assert_eq!(
        problems("js.stripe.com | stripe\napi.stripe.com | stripe\n"),
        ["hosts.txt: the row of api.stripe.com is out of order"]
    );
    assert_eq!(
        problems("api.stripe.com | stripe\napi.stripe.com | supabase\n"),
        ["hosts.txt: the host api.stripe.com is on two rows"]
    );
}

#[test]
fn a_target_with_only_a_host_row_is_named() {
    let catalog = catalog();
    assert!(catalog.target("cloudflare-turnstile").is_some());
    assert!(
        !catalog
            .packages()
            .iter()
            .any(|row| row.target == Some("cloudflare-turnstile"))
    );
    assert_eq!(
        target(catalog, "challenges.cloudflare.com"),
        Some(Some("cloudflare-turnstile"))
    );
}

#[test]
fn the_longest_prefix_owns_a_variable() {
    let catalog = catalog();
    let gemini = catalog.target("google-gemini").unwrap();
    let google = catalog.target("google").unwrap();
    assert!(catalog.owns_by_name(gemini, "GOOGLE_GENERATIVE_AI_API_KEY"));
    assert!(!catalog.owns_by_name(google, "GOOGLE_GENERATIVE_AI_API_KEY"));
    assert!(catalog.owns_by_name(google, "GOOGLE_CLIENT_ID"));
    assert!(!catalog.owns_by_name(gemini, "GOOGLE_CLIENT_ID"));
    let redis = catalog.target("redis").unwrap();
    assert_eq!(redis.role, Role::Data);
    assert!(catalog.owns_by_name(redis, "UPSTASH_REDIS_REST_URL"));
}
