//! Map data made in the tests of the levels, the change and the impact,
//! and the map of `example-shop` (03f) as far as these tests need it.

use ikarita_model::{
    Description, FactKind, Found, Kind, Map, NotLookedFor, Part, Place, Relation, StableName,
};

use super::name;

/// The kind of a stable name, from its prefix.
fn kind_of(stable_name: &str) -> Kind {
    let prefix = stable_name.split(':').next().unwrap_or_default();
    match prefix {
        "crate" => Kind::Crate,
        "module" => Kind::Module,
        "go-module" => Kind::GoModule,
        "go-package" => Kind::GoPackage,
        "d1" => Kind::D1,
        "r2" => Kind::R2,
        "kv" => Kind::Kv,
        "queue" => Kind::Queue,
        _ => Kind::DurableObject,
    }
}

/// A description with one doc comment.
pub(crate) fn described(text: &str) -> Option<Description> {
    Some(Description {
        summary: text.to_owned(),
        doc_comment: Some(ikarita_model::Text {
            text: text.to_owned(),
            place: Place::line("src/lib.rs", 1),
            last_line: 1,
        }),
        cargo_description: None,
    })
}

/// Map data made step by step. Each code part has a description unless
/// the test removes it.
#[derive(Clone)]
pub(crate) struct MapMaker {
    pub map: Map,
}

impl MapMaker {
    pub(crate) fn new() -> Self {
        MapMaker {
            map: Map {
                format: ikarita_model::FORMAT,
                parts: Vec::new(),
                relations: Vec::new(),
                not_looked_for: vec![NotLookedFor {
                    text: "SQL tables".to_owned(),
                    place: None,
                }],
            },
        }
    }

    /// A part with its parent.
    pub(crate) fn part(mut self, stable_name: &str, parent: Option<&str>) -> Self {
        let kind = kind_of(stable_name);
        let label = stable_name.rsplit([':', '/']).next().unwrap_or(stable_name);
        self.map.parts.push(Part {
            name: name(stable_name),
            kind,
            label: label.to_owned(),
            parent: parent.map(name),
            outputs: if matches!(kind, Kind::Crate | Kind::GoPackage) {
                vec![ikarita_model::Output::Library]
            } else {
                Vec::new()
            },
            description: if kind.is_data_store() {
                None
            } else {
                described(&format!("The part {label}."))
            },
            facts: Vec::new(),
            tags: Vec::new(),
            entry_points: Vec::new(),
            pages: Vec::new(),
            code: if kind.is_data_store() {
                Place::line("wrangler.toml", 1)
            } else {
                Place::file(&format!("{label}.rs"))
            },
            span: None,
            files: Vec::new(),
        });
        self
    }

    /// Parts of level 1.
    pub(crate) fn tops(self, names: &[&str]) -> Self {
        names
            .iter()
            .fold(self, |maker, part| maker.part(part, None))
    }

    /// Parts inside one parent.
    pub(crate) fn inside(self, parent: &str, names: &[&str]) -> Self {
        names
            .iter()
            .fold(self, |maker, part| maker.part(part, Some(parent)))
    }

    /// A relation from one fact.
    pub(crate) fn uses(mut self, from: &str, to: &str, fact: FactKind) -> Self {
        let found = Found {
            fact,
            place: Place::line(&format!("{from}.rs"), 1),
            name: (fact == FactKind::Binding).then(|| "B".to_owned()),
        };
        match self
            .map
            .relations
            .iter_mut()
            .find(|relation| relation.from.as_str() == from && relation.to.as_str() == to)
        {
            Some(relation) => relation.found.push(found),
            None => self.map.relations.push(Relation {
                from: name(from),
                to: name(to),
                exact: false,
                found: vec![found],
            }),
        }
        self
    }

    /// Changes one part.
    pub(crate) fn with(mut self, stable_name: &str, change: impl FnOnce(&mut Part)) -> Self {
        if let Some(part) = self
            .map
            .parts
            .iter_mut()
            .find(|part| part.name.as_str() == stable_name)
        {
            change(part);
        }
        self
    }

    /// Removes a part and each relation to or from it.
    pub(crate) fn without(mut self, stable_name: &str) -> Self {
        let gone = name(stable_name);
        self.map.parts.retain(|part| part.name != gone);
        self.map
            .relations
            .retain(|relation| relation.from != gone && relation.to != gone);
        self
    }

    /// Removes one relation.
    pub(crate) fn without_relation(mut self, from: &str, to: &str) -> Self {
        self.map
            .relations
            .retain(|relation| !(relation.from.as_str() == from && relation.to.as_str() == to));
        self
    }

    /// The map data, sorted and checked.
    pub(crate) fn build(self) -> Map {
        let mut map = self.map;
        map.sort();
        if let Err(problem) = map.check() {
            panic!("the map of the test breaks a rule: {problem}");
        }
        map
    }
}

/// The stable name of a module of `example-shop`.
pub(crate) fn module(path: &str) -> String {
    format!("module:{path}")
}

/// The parts and relations of `example-shop` (03f), with no files, entry
/// points or facts.
pub(crate) fn shop() -> MapMaker {
    use FactKind::{Binding, CargoDependency, GoImport, UseLine};
    let api = "crate:shop-api";
    let core = "crate:shop-core";
    let store = "crate:shop-store";
    let notify = "crate:shop-notify";
    let sync = "go-module:tools/sync";
    let modules = |crate_name: &str, names: &[&str]| -> Vec<String> {
        names
            .iter()
            .map(|module_name| module(&format!("{crate_name}::{module_name}")))
            .collect()
    };
    let api_modules = modules("shop-api", &["auth", "error", "mcp", "routes", "state"]);
    let routes_modules = modules(
        "shop-api",
        &["routes::orders", "routes::products", "routes::refunds"],
    );
    let core_modules = modules(
        "shop-core",
        &["money", "order", "pricing", "product", "stock"],
    );
    let store_modules = modules("shop-store", &["files", "migrate", "orders", "products"]);
    let mut maker = MapMaker::new().tops(&[
        api,
        "crate:shop-admin",
        "crate:shop-cli",
        core,
        notify,
        store,
        sync,
        "d1:shop-production",
        "r2:shop-files",
    ]);
    for (parent, list) in [
        (api, api_modules),
        ("module:shop-api::routes", routes_modules),
        (core, core_modules),
        (store, store_modules),
    ] {
        for child in &list {
            maker = maker.part(child, Some(parent));
        }
    }
    let packages = [
        "go-package:tools/sync",
        "go-package:tools/sync/cmd/sync",
        "go-package:tools/sync/internal/diff",
        "go-package:tools/sync/internal/shopapi",
        "go-package:tools/sync/internal/supplier",
    ];
    maker = maker.inside(sync, &packages);
    maker = maker.with(notify, |part| part.description = None);
    for (from, to) in [
        (api, core),
        (api, notify),
        (api, store),
        ("crate:shop-admin", core),
        ("crate:shop-admin", store),
        ("crate:shop-cli", core),
        ("crate:shop-cli", store),
        (store, core),
        (notify, core),
    ] {
        maker = maker.uses(from, to, CargoDependency);
    }
    let r2 = "r2:shop-files";
    let d1 = "d1:shop-production";
    let m = |path: &str| module(path);
    let uses: Vec<(String, &str, FactKind)> = vec![
        (api.to_owned(), r2, Binding),
        (m("shop-api::auth"), "module:shop-api::error", UseLine),
        (m("shop-api::auth"), "module:shop-api::state", UseLine),
        (m("shop-api::mcp"), core, UseLine),
        (m("shop-api::mcp"), "module:shop-api::auth", UseLine),
        (m("shop-api::mcp"), "module:shop-api::error", UseLine),
        (m("shop-api::mcp"), "module:shop-api::state", UseLine),
        (m("shop-api::routes::orders"), core, UseLine),
        (m("shop-api::routes::orders"), notify, UseLine),
        (
            m("shop-api::routes::orders"),
            "module:shop-api::routes::products",
            UseLine,
        ),
        (m("shop-api::routes::products"), core, UseLine),
        (m("shop-api::routes::products"), r2, Binding),
        (m("shop-api::routes::refunds"), core, UseLine),
        (m("shop-api::routes::refunds"), notify, UseLine),
        (
            m("shop-api::routes::refunds"),
            "module:shop-api::routes::orders",
            UseLine,
        ),
        (
            m("shop-api::routes::refunds"),
            "module:shop-api::auth",
            UseLine,
        ),
        (
            m("shop-api::routes::refunds"),
            "module:shop-api::error",
            UseLine,
        ),
        (
            m("shop-api::routes::refunds"),
            "module:shop-api::state",
            UseLine,
        ),
        (m("shop-api::state"), store, UseLine),
        (m("shop-core::order"), "module:shop-core::pricing", UseLine),
        (m("shop-core::pricing"), "module:shop-core::order", UseLine),
        (m("shop-store::files"), r2, Binding),
        (m("shop-store::migrate"), d1, Binding),
        (m("shop-store::orders"), d1, Binding),
        (m("shop-store::orders"), core, UseLine),
        (m("shop-store::products"), d1, Binding),
    ];
    for (from, to, fact) in uses {
        maker = maker.uses(&from, to, fact);
    }
    for package in [packages[0], packages[2], packages[3], packages[4]] {
        maker = maker.uses(packages[1], package, GoImport);
    }
    maker
}

/// The stable name of a test, as a `StableName`.
pub(crate) fn stable(text: &str) -> StableName {
    name(text)
}
