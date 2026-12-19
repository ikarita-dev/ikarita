//! The line from a website to its API (22c, "The tests"): the three cases
//! of a server, one owner, two owners, none, a server that contains the
//! file, two servers and the entry.

use ikarita_model::{
    EntryPoint, Facts, Interface, PartFact, PartKind, PathCallFact, Place, ReaderId, Role,
    StableName,
};

use super::{NO_SERVER, Servers, calls_uses};
use crate::run::ReaderFacts;

const APP: PartKind = PartKind::new("app", Role::App, "app");
const FILE: PartKind = PartKind::new("file", Role::Inside, "file");

fn part(kind: &PartKind, name: &str, parent: Option<&str>, word: &str) -> PartFact {
    let mut part = PartFact::new(StableName::from_text(name), kind, name, Place::file("a"));
    part.parent = parent.map(StableName::from_text);
    word.clone_into(&mut part.word);
    part
}

fn route(mut part: PartFact, label: &str) -> PartFact {
    part.entry_points.push(EntryPoint {
        interface: Interface::Rest,
        label: label.to_owned(),
        pattern: "next-app-route".to_owned(),
        place: Place::line("a", 1),
    });
    part
}

fn call(from: &str, path: &str, open: bool, line: u32) -> PathCallFact {
    PathCallFact {
        from: StableName::from_text(from),
        path: path.to_owned(),
        open,
        method: Some("GET".to_owned()),
        place: Place::line(from.trim_start_matches("file:"), line),
    }
}

fn with_method(mut fact: PathCallFact, method: Option<&str>) -> PathCallFact {
    fact.method = method.map(str::to_owned);
    fact
}

fn run(
    parts: Vec<PartFact>,
    calls: Vec<PathCallFact>,
    servers: &Servers,
) -> (Vec<String>, Vec<String>) {
    let all = [ReaderFacts {
        reader: ReaderId::Js,
        facts: Facts {
            parts,
            path_calls: calls,
            ..Facts::default()
        },
    }];
    let (uses, entries) = calls_uses(&all, servers);
    (
        uses.iter()
            .map(|u| format!("{} -> {} {}", u.from, u.to, u.name.as_deref().unwrap_or("")))
            .collect(),
        entries
            .iter()
            .map(|e| {
                format!(
                    "{} {}",
                    e.text,
                    e.place.as_ref().map_or(String::new(), |p| p.path.clone())
                )
            })
            .collect(),
    )
}

fn pair(a: &str, b: &str) -> (StableName, StableName) {
    (StableName::from_text(a), StableName::from_text(b))
}

#[test]
fn a_worker_that_serves_the_website_with_and_without_a_route() {
    let parts = vec![
        part(&APP, "app:web", None, "Vite website"),
        part(&FILE, "file:web/src/forecast.ts", Some("app:web"), ""),
        part(&APP, "app:api", None, "crate"),
        route(
            part(&FILE, "file:api/src/orders.rs", Some("app:api"), ""),
            "GET /api/orders/{id}",
        ),
    ];
    let servers = Servers {
        serves: vec![pair("app:api", "app:web")],
        inner: Vec::new(),
    };
    let calls = vec![
        call("file:web/src/forecast.ts", "/api/forecast", true, 3),
        call("file:web/src/forecast.ts", "/api/orders/", true, 5),
    ];
    let (uses, entries) = run(parts, calls, &servers);
    assert_eq!(
        uses,
        [
            "file:web/src/forecast.ts -> app:api /api/forecast",
            "file:web/src/forecast.ts -> file:api/src/orders.rs /api/orders/",
        ]
    );
    assert!(entries.is_empty());
}

#[test]
fn a_framework_with_one_owner_two_owners_and_none() {
    let parts = vec![
        part(&APP, "app:shop", None, "Next.js app"),
        part(&FILE, "file:components/Form.tsx", Some("app:shop"), ""),
        route(
            part(&FILE, "file:app/api/orders/route.ts", Some("app:shop"), ""),
            "POST /api/orders",
        ),
        route(
            part(&FILE, "file:app/api/a/route.ts", Some("app:shop"), ""),
            "GET /api/v/[x]",
        ),
        route(
            part(&FILE, "file:app/api/b/route.ts", Some("app:shop"), ""),
            "GET /api/v/b",
        ),
    ];
    let calls = vec![
        call("file:components/Form.tsx", "/api/orders", false, 4),
        call("file:components/Form.tsx", "/api/missing/x", false, 5),
        call("file:components/Form.tsx", "/api/v/b", false, 6),
        call("file:app/api/orders/route.ts", "/api/orders", false, 2),
    ];
    let (uses, entries) = run(parts, calls, &Servers::default());
    assert_eq!(
        uses,
        ["file:components/Form.tsx -> file:app/api/orders/route.ts /api/orders"]
    );
    assert!(entries.is_empty());
}

#[test]
fn a_worker_in_the_same_app_two_servers_and_the_entry() {
    let parts = vec![
        part(&APP, "app:combo", None, "Vite website"),
        part(&FILE, "file:src/app.ts", Some("app:combo"), ""),
        part(&FILE, "file:worker/index.ts", Some("app:combo"), ""),
        part(&APP, "app:lonely", None, "Vite website"),
        part(&FILE, "file:lonely/a.ts", Some("app:lonely"), ""),
        part(&FILE, "file:lonely/b.ts", Some("app:lonely"), ""),
        part(&APP, "app:edge", None, "crate"),
    ];
    let servers = Servers {
        serves: vec![pair("app:edge", "app:combo")],
        inner: vec![
            pair("file:worker/index.ts", "app:combo"),
            pair("app:combo", "app:combo"),
        ],
    };
    let calls = vec![
        call("file:src/app.ts", "/api/items", false, 2),
        call("file:lonely/b.ts", "/api/x", false, 1),
        call("file:lonely/a.ts", "/api/y", false, 9),
    ];
    let (uses, entries) = run(parts, calls, &servers);
    assert_eq!(
        uses,
        [
            "file:src/app.ts -> app:edge /api/items",
            "file:src/app.ts -> file:worker/index.ts /api/items",
        ]
    );
    assert_eq!(entries, [format!("{NO_SERVER} lonely/a.ts")]);
}

#[test]
fn the_method_of_a_call_chooses_between_two_owners_of_a_path() {
    let parts = vec![
        part(&APP, "app:music", None, "Rails app"),
        part(
            &FILE,
            "file:app/javascript/player.js",
            Some("app:music"),
            "",
        ),
        route(
            part(
                &FILE,
                "file:app/controllers/history.rb",
                Some("app:music"),
                "",
            ),
            "GET /history",
        ),
        route(
            part(
                &FILE,
                "file:app/controllers/plays.rb",
                Some("app:music"),
                "",
            ),
            "POST /history",
        ),
        route(
            part(&FILE, "file:app/controllers/any.rb", Some("app:music"), ""),
            "ANY /items",
        ),
        route(
            part(
                &FILE,
                "file:app/controllers/items.rb",
                Some("app:music"),
                "",
            ),
            "GET /items",
        ),
    ];
    let player = "file:app/javascript/player.js";
    let calls = vec![
        with_method(call(player, "/history", false, 2), Some("POST")),
        call(player, "/history", false, 3),
        with_method(call(player, "/history", false, 4), None),
        with_method(call(player, "/items", false, 5), Some("DELETE")),
        call(player, "/items", false, 6),
    ];
    let (uses, entries) = run(parts, calls, &Servers::default());
    assert_eq!(
        uses,
        [
            "file:app/javascript/player.js -> file:app/controllers/any.rb /items",
            "file:app/javascript/player.js -> file:app/controllers/history.rb /history",
            "file:app/javascript/player.js -> file:app/controllers/plays.rb /history",
        ]
    );
    assert!(entries.is_empty());
}
