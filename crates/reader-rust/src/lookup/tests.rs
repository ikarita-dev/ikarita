use super::*;

use ikarita_model::CrateKey;

/// The module paths of a target, with their stable names, in the crate.
fn modules(krate: &str, paths: &[&str]) -> HashMap<Vec<String>, StableName> {
    let key = CrateKey::new(krate);
    paths
        .iter()
        .map(|path| {
            let segments: Vec<&str> = path.split("::").collect();
            let name = StableName::of_module(&key, None, &segments).expect("a valid name");
            (
                segments.iter().map(|name| (*name).to_owned()).collect(),
                name,
            )
        })
        .collect()
}

fn path(text: &str) -> CodePath {
    let leading_colon = text.starts_with("::");
    CodePath {
        leading_colon,
        segments: text
            .trim_start_matches("::")
            .split("::")
            .map(str::to_owned)
            .collect(),
        line: 1,
    }
}

fn names(list: &[(&str, usize)]) -> HashMap<String, usize> {
    list.iter()
        .map(|(name, index)| ((*name).to_owned(), *index))
        .collect()
}

struct Fixture {
    app: HashMap<Vec<String>, StableName>,
    core: HashMap<Vec<String>, StableName>,
    app_name: StableName,
    core_name: StableName,
}

fn fixture() -> Fixture {
    Fixture {
        app: modules("app", &["api", "api::handlers", "jobs", "summary"]),
        core: modules("app-core", &["money", "money::rates", "order"]),
        app_name: StableName::of_crate(&CrateKey::new("app")),
        core_name: StableName::of_crate(&CrateKey::new("app-core")),
    }
}

fn lookup(fixture: &Fixture, edition_2015: bool) -> Lookup<'_> {
    Lookup {
        crates: vec![
            CrateLookup {
                name: &fixture.app_name,
                library: Some(0),
                targets: vec![TargetLookup {
                    modules: &fixture.app,
                    edition_2015,
                    crate_names: names(&[("app_core", 1), ("core_old", 1)]),
                }],
            },
            CrateLookup {
                name: &fixture.core_name,
                library: Some(0),
                targets: vec![TargetLookup {
                    modules: &fixture.core,
                    edition_2015: false,
                    crate_names: HashMap::new(),
                }],
            },
        ],
    }
}

fn resolve(
    lookup: &Lookup,
    module: &[&str],
    text: &str,
    in_use: bool,
    aliases: &[(&str, &str)],
) -> Option<String> {
    let module: Vec<String> = module.iter().map(|name| (*name).to_owned()).collect();
    let aliases: HashMap<String, CodePath> = aliases
        .iter()
        .map(|(alias, text)| ((*alias).to_owned(), path(text)))
        .collect();
    let at = At {
        krate: 0,
        target: 0,
        module: &module,
    };
    lookup
        .resolve(at, &path(text), in_use, &aliases)
        .map(ToString::to_string)
}

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

#[test]
fn each_start_of_step_1() {
    let fixture = fixture();
    let lookup = lookup(&fixture, false);
    let api = ["api"];
    assert_eq!(
        resolve(&lookup, &api, "crate::jobs::Job", true, &[]),
        some("module:app::jobs")
    );
    assert_eq!(
        resolve(&lookup, &api, "self::handlers::run", false, &[]),
        some("module:app::api::handlers")
    );
    assert_eq!(
        resolve(
            &lookup,
            &["api", "handlers"],
            "super::super::jobs",
            true,
            &[]
        ),
        some("module:app::jobs")
    );
    assert_eq!(resolve(&lookup, &api, "super::super::x", true, &[]), None);
    assert_eq!(
        resolve(&lookup, &api, "::app_core::order::Order", false, &[]),
        some("module:app-core::order")
    );
    assert_eq!(resolve(&lookup, &api, "::jobs::Job", false, &[]), None);
    assert_eq!(
        resolve(&lookup, &api, "handlers::run", false, &[]),
        some("module:app::api::handlers")
    );
    assert_eq!(
        resolve(&lookup, &api, "app_core::money::rates::Rate", true, &[]),
        some("module:app-core::money::rates")
    );
    assert_eq!(
        resolve(&lookup, &api, "std::collections::HashMap", true, &[]),
        None
    );
    assert_eq!(resolve(&lookup, &api, "jobs::Job", true, &[]), None);
}

#[test]
fn an_item_stops_at_its_module_and_a_root_gives_the_crate() {
    let fixture = fixture();
    let lookup = lookup(&fixture, false);
    assert_eq!(
        resolve(&lookup, &[], "app_core::Money", true, &[]),
        some("crate:app-core")
    );
    assert_eq!(
        resolve(&lookup, &[], "app_core::order::Order::new", false, &[]),
        some("module:app-core::order")
    );
    assert_eq!(
        resolve(&lookup, &["jobs"], "crate::Item", true, &[]),
        some("crate:app")
    );
}

#[test]
fn an_alias_replaces_the_first_name_one_time() {
    let fixture = fixture();
    let lookup = lookup(&fixture, false);
    let aliases = [
        ("money", "app_core::money"),
        ("Rate", "app_core::money::rates::Rate"),
    ];
    assert_eq!(
        resolve(&lookup, &["api"], "money::convert", false, &aliases),
        some("module:app-core::money")
    );
    assert_eq!(
        resolve(&lookup, &["api"], "Rate::new", false, &aliases),
        some("module:app-core::money::rates")
    );
    // An alias whose path starts with its own name: no loop.
    let own = [("app_core", "app_core"), ("log", "log::log")];
    assert_eq!(
        resolve(&lookup, &[], "app_core::order::X", false, &own),
        some("module:app-core::order")
    );
    assert_eq!(resolve(&lookup, &[], "log::log", true, &own), None);
    // Two aliases that name each other: each is used at most one time.
    let cycle = [("a", "b::x"), ("b", "a::y")];
    assert_eq!(resolve(&lookup, &[], "a::z", false, &cycle), None);
    // A keyword and a leading `::` are never an alias.
    let keyword = [("crate", "app_core"), ("jobs", "app_core::order")];
    assert_eq!(
        resolve(&lookup, &[], "crate::jobs", true, &keyword),
        some("module:app::jobs")
    );
    assert_eq!(resolve(&lookup, &[], "::jobs::x", false, &keyword), None);
}

#[test]
fn edition_2015_a_use_path_and_a_leading_colon_start_at_the_root() {
    let fixture = fixture();
    let lookup = lookup(&fixture, true);
    let api = ["api"];
    assert_eq!(
        resolve(&lookup, &api, "summary::Line", true, &[]),
        some("module:app::summary")
    );
    assert_eq!(resolve(&lookup, &api, "summary::Line", false, &[]), None);
    assert_eq!(
        resolve(&lookup, &api, "::summary::Line", false, &[]),
        some("module:app::summary")
    );
    assert_eq!(
        resolve(&lookup, &api, "core_old::order::Order", true, &[]),
        some("module:app-core::order")
    );
    // The path of an alias is a path of a use item.
    let aliases = [("Line", "summary::Line")];
    assert_eq!(
        resolve(&lookup, &api, "Line::new", false, &aliases),
        some("module:app::summary")
    );
}

#[test]
fn a_long_chain_of_aliases_ends_in_linear_time() {
    let fixture = fixture();
    let lookup = lookup(&fixture, false);
    let count = 20_000;
    let aliases: HashMap<String, CodePath> = (0..count)
        .map(|at| (format!("a{at}"), path(&format!("a{}::x", at + 1))))
        .collect();
    let module: Vec<String> = Vec::new();
    let at = At {
        krate: 0,
        target: 0,
        module: &module,
    };
    let started = std::time::Instant::now();
    assert_eq!(lookup.resolve(at, &path("a0::y"), false, &aliases), None);
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
}
