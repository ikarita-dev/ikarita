use super::*;

use ikarita_model::CrateKey;

/// The module paths of a target, with their stable names, in the crate.
fn modules(krate: &str, paths: &[&str]) -> (ModuleIds, HashMap<usize, StableName>) {
    let key = CrateKey::new(krate);
    let mut ids = ModuleIds::default();
    let mut names = HashMap::new();
    for path in paths {
        let segments: Vec<&str> = path.split("::").collect();
        let name = StableName::of_module(&key, None, &segments).expect("a valid name");
        let id = segments
            .iter()
            .fold(ROOT, |parent, segment| ids.child(parent, segment));
        names.insert(id, name);
    }
    (ids, names)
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
    app: (ModuleIds, HashMap<usize, StableName>),
    core: (ModuleIds, HashMap<usize, StableName>),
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
    Lookup::new(vec![
        CrateLookup {
            name: &fixture.app_name,
            ids: &fixture.app.0,
            library: Some(0),
            targets: vec![TargetLookup {
                modules: &fixture.app.1,
                edition_2015,
                crate_names: names(&[("app_core", 1), ("core_old", 1)]),
            }],
        },
        CrateLookup {
            name: &fixture.core_name,
            ids: &fixture.core.0,
            library: Some(0),
            targets: vec![TargetLookup {
                modules: &fixture.core.1,
                edition_2015: false,
                crate_names: HashMap::new(),
            }],
        },
    ])
}

fn at(lookup: &Lookup, module: &[&str]) -> At {
    let node = lookup.crates[0]
        .ids
        .path(module)
        .expect("the module is in the tree");
    At {
        krate: 0,
        target: 0,
        node,
    }
}

fn resolve(
    lookup: &Lookup,
    module: &[&str],
    text: &str,
    in_use: bool,
    aliases: &[(&str, &str)],
) -> Option<String> {
    let at = at(lookup, module);
    let paths: Vec<(&str, CodePath)> = aliases
        .iter()
        .map(|(alias, text)| (*alias, path(text)))
        .collect();
    let table = lookup.alias_table(at, paths.iter().map(|(alias, path)| (*alias, path)));
    lookup
        .resolve(at, &path(text), in_use, &table)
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
    // Two aliases that name each other: no relation, in each order.
    for cycle in [
        [("a", "b::x"), ("b", "a::y")],
        [("b", "a::y"), ("a", "b::x")],
    ] {
        assert_eq!(resolve(&lookup, &[], "a::z", false, &cycle), None);
        assert_eq!(resolve(&lookup, &[], "b::z", false, &cycle), None);
    }
    // A path that starts with an alias that leads into a cycle.
    let into = [("c", "a::w"), ("a", "b::x"), ("b", "a::y"), ("d", "jobs")];
    assert_eq!(resolve(&lookup, &[], "c::z", false, &into), None);
    assert_eq!(
        resolve(&lookup, &[], "d::z", false, &into),
        some("module:app::jobs")
    );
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
fn self_then_an_alias_of_the_module() {
    let fixture = fixture();
    let lookup = lookup(&fixture, false);
    let aliases = [("a0", "self::a1"), ("a1", "app_core::money")];
    assert_eq!(
        resolve(&lookup, &["api"], "self::a0::rates::f", false, &aliases),
        some("module:app-core::money::rates")
    );
    assert_eq!(
        resolve(&lookup, &["api"], "self::handlers::f", false, &aliases),
        some("module:app::api::handlers")
    );
}

#[test]
fn a_chain_of_10_000_aliases_and_10_000_paths_takes_linear_steps() {
    let fixture = fixture();
    let lookup = lookup(&fixture, false);
    let count = 10_000;
    let mut paths: Vec<(String, CodePath)> = (0..count)
        .map(|at| (format!("a{at}"), path(&format!("a{}::x", at + 1))))
        .collect();
    paths.push((format!("a{count}"), path("app_core::money")));
    let at = at(&lookup, &[]);
    let table = lookup.alias_table(at, paths.iter().map(|(alias, path)| (alias.as_str(), path)));
    for index in 0..count {
        let found = lookup.resolve(at, &path(&format!("a{index}::y")), false, &table);
        // Each name after `money` is not a module: the walk stays there.
        assert_eq!(
            found.map(ToString::to_string).as_deref(),
            Some("module:app-core::money")
        );
    }
    // A few steps for each alias and for each path, not one for each
    // alias of the chain for each path.
    assert!(lookup.steps() < 10 * 2 * 10_001, "{} steps", lookup.steps());
}
