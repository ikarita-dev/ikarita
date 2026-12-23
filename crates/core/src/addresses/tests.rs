//! The address join (22a, "The tests"): the five steps, the guard of the
//! own hosts, a host above an own host, the site and its shared suffixes,
//! the label of one and two hosts.

use ikarita_model::{
    AddressFact, FactKind, FactName, Facts, Folder, PartFact, PartKind, Place, ReaderId, Role,
    RouteFact, StableName,
};

use super::{address_join, site_of};
use crate::merge::Use;
use crate::run::ReaderFacts;
use crate::services::catalog_join;

const APP: PartKind = PartKind::new("crate", Role::App, "crate");

fn app(name: &str, folder: &str) -> PartFact {
    let mut part = PartFact::new(StableName::from_text(name), &APP, name, Place::file("a"));
    part.folder = Some(Folder::new(folder).expect("a folder"));
    part
}

fn address(from: &str, host: &str, request: bool, path: &str) -> AddressFact {
    AddressFact {
        from: StableName::from_text(from),
        host: host.to_owned(),
        request,
        variable: None,
        place: Place::line(path, 3),
    }
}

fn all(addresses: Vec<AddressFact>, routes: Vec<RouteFact>) -> Vec<ReaderFacts> {
    vec![
        ReaderFacts {
            reader: ReaderId::Rust,
            facts: Facts {
                parts: vec![
                    app("crate:api", "crates/api"),
                    app("crate:cli", "crates/cli"),
                    app("crate:card", "crates/card"),
                ],
                addresses,
                ..Facts::default()
            },
        },
        ReaderFacts {
            reader: ReaderId::Wrangler,
            facts: Facts {
                routes,
                ..Facts::default()
            },
        },
    ]
}

fn route(host: &str) -> RouteFact {
    RouteFact {
        main_path: "crates/api/build/index.js".to_owned(),
        host: host.to_owned(),
        place: Place::line("wrangler.toml", 4),
    }
}

fn uses_text(uses: &[Use]) -> Vec<String> {
    uses.iter()
        .map(|item| {
            format!(
                "{} -> {} {}",
                item.from,
                item.to,
                item.name.as_deref().unwrap_or("")
            )
        })
        .collect()
}

#[test]
fn the_site_of_a_host() {
    assert_eq!(site_of("api.nasa.gov"), "nasa.gov");
    assert_eq!(site_of("images-api.nasa.gov"), "nasa.gov");
    assert_eq!(site_of("zippopotam.us"), "zippopotam.us");
    assert_eq!(site_of("api.acme.co.uk"), "acme.co.uk");
    assert_eq!(site_of("shop-api.acme.workers.dev"), "acme.workers.dev");
    assert_eq!(site_of("acme.gov.uk"), "gov.uk");
}

#[test]
fn the_five_steps() {
    let facts = all(
        vec![
            address(
                "crate:cli",
                "shop.acme.dev",
                false,
                "crates/cli/src/main.rs",
            ),
            address("crate:cli", "acme.dev", true, "crates/cli/src/main.rs"),
            address(
                "crate:cli",
                "api.stripe.com",
                false,
                "crates/cli/src/main.rs",
            ),
            address("crate:cli", "api.nasa.gov", true, "crates/cli/src/main.rs"),
            address(
                "crate:cli",
                "images-api.nasa.gov",
                true,
                "crates/cli/src/b.rs",
            ),
            address(
                "crate:cli",
                "www.acme-site.dev",
                false,
                "crates/cli/src/main.rs",
            ),
            address("crate:cli", "www.w3.org", true, "crates/cli/src/main.rs"),
            address(
                "crate:cli",
                "blog.example.com",
                true,
                "crates/cli/src/main.rs",
            ),
        ],
        vec![route("shop.acme.dev")],
    );
    let files = ["crates/cli/src/main.rs".to_owned()];
    let found = address_join(&facts, &[], &files);
    assert_eq!(
        uses_text(&found.own),
        ["crate:cli -> crate:api shop.acme.dev"]
    );
    assert_eq!(found.services.len(), 1);
    assert_eq!(found.services[0].0.id, "stripe");
    assert_eq!(found.web_parts.len(), 1);
    let web = &found.web_parts[0];
    assert_eq!(web.name.to_string(), "web-address:nasa.gov");
    assert_eq!(web.label, "nasa.gov");
    assert_eq!(web.word, "web address");
    assert_eq!(web.role, Role::Outside);
    let hosts: Vec<&str> = web
        .facts
        .iter()
        .filter(|f| f.name == FactName::Host)
        .map(|f| f.value.as_str())
        .collect();
    assert_eq!(hosts, ["api.nasa.gov", "images-api.nasa.gov"]);
    assert_eq!(found.web_uses.len(), 2);
    assert!(found.web_uses.iter().all(|u| u.fact == FactKind::Address));
}

#[test]
fn one_host_is_the_label() {
    let facts = all(
        vec![address(
            "crate:cli",
            "api.zippopotam.us",
            true,
            "crates/cli/src/main.rs",
        )],
        Vec::new(),
    );
    let found = address_join(&facts, &[], &[]);
    assert_eq!(found.web_parts[0].label, "api.zippopotam.us");
    assert_eq!(
        found.web_parts[0].name.to_string(),
        "web-address:zippopotam.us"
    );
}

#[test]
fn the_guard_of_an_own_host() {
    let facts = all(
        vec![
            address(
                "crate:card",
                "shop.acme.dev",
                false,
                "crates/card/src/lib.rs",
            ),
            address("crate:api", "shop.acme.dev", false, "crates/api/src/lib.rs"),
        ],
        vec![route("shop.acme.dev")],
    );
    let uses = [Use {
        from: StableName::from_text("crate:api"),
        to: StableName::from_text("crate:card"),
        fact: FactKind::CargoDependency,
        place: Place::line("crates/api/Cargo.toml", 7),
        name: None,
    }];
    let found = address_join(&facts, &uses, &[]);
    assert!(found.own.is_empty(), "{:?}", uses_text(&found.own));
}

#[test]
fn a_package_and_an_address_of_one_service_give_one_part() {
    let mut facts = all(
        vec![address(
            "crate:cli",
            "api.resend.com",
            true,
            "crates/cli/src/mail.rs",
        )],
        Vec::new(),
    );
    facts[0].facts.packages.push(ikarita_model::PackageFact {
        from: StableName::from_text("crate:cli"),
        ecosystem: ikarita_model::Ecosystem::Crates,
        name: "resend-rs".to_owned(),
        declared: true,
        place: Place::line("crates/cli/Cargo.toml", 8),
        package: "resend-rs".to_owned(),
        variants: Vec::new(),
        version: Some("0.9".to_owned()),
        manifest: "crates/cli/Cargo.toml".to_owned(),
        schema: None,
        by_default: false,
    });
    let found = address_join(&facts, &[], &[]);
    let (parts, uses) = catalog_join(&facts, &found.services);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].name.to_string(), "service:resend");
    assert!(
        parts[0]
            .facts
            .iter()
            .any(|f| f.name == FactName::Host && f.value == "api.resend.com")
    );
    let facts_of: Vec<FactKind> = uses.iter().map(|u| u.fact).collect();
    assert_eq!(facts_of, [FactKind::Package, FactKind::Address]);
}

/// A variable of the file of an address (22a, D323): a service keeps it
/// only with its own prefix, a web address never; the host comes first.
#[test]
fn a_service_keeps_only_its_own_variables_and_a_web_address_none() {
    let mut facts = all(
        vec![
            address(
                "crate:cli",
                "api.resend.com",
                true,
                "crates/cli/src/mail.rs",
            ),
            address(
                "crate:cli",
                "api.supadata.ai",
                true,
                "crates/cli/src/mail.rs",
            ),
        ],
        Vec::new(),
    );
    for name in ["RESEND_API_KEY", "SUPADATA_API_KEY", "SHOP_REGION"] {
        facts[0].facts.variables.push(ikarita_model::VariableFact {
            from: StableName::from_text("crate:cli"),
            name: name.to_owned(),
            place: Place::line("crates/cli/src/mail.rs", 9),
        });
    }
    let found = address_join(&facts, &[], &[]);
    let web: Vec<(FactName, &str)> = found.web_parts[0]
        .facts
        .iter()
        .map(|f| (f.name, f.value.as_str()))
        .collect();
    assert_eq!(web, [(FactName::Host, "api.supadata.ai")]);
    let (parts, _) = catalog_join(&facts, &found.services);
    let service: Vec<(FactName, &str)> = parts[0]
        .facts
        .iter()
        .map(|f| (f.name, f.value.as_str()))
        .collect();
    assert_eq!(
        service,
        [
            (FactName::Host, "api.resend.com"),
            (FactName::Variable, "RESEND_API_KEY"),
        ]
    );
}
