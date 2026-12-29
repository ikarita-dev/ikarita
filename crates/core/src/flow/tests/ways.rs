//! An App that two programs start (33k): a request comes in at two files.

use ikarita_model::WayInFact;

use super::*;

/// The desk joins the addresses of the shop to two of its own, and starts the
/// app of `routes.rs` too.
fn two(ways_in: Vec<WayInFact>) -> CoreMap {
    let mut own = facts();
    for (label, to) in [("GET /desk", "desk"), ("GET /desk/stock", "stock")] {
        own.starts.push(RouteStart {
            owner: name("module:shop::desk"),
            label: label.to_owned(),
            place: Place::file("src/desk.rs"),
            way_in: "src/desk.rs".to_owned(),
            through: Vec::new(),
            to: Some(Stop::member(&format!("src/{to}.rs"), "one")),
        });
    }
    own.starts.push(RouteStart {
        label: "GET /clock".to_owned(),
        ..own.starts[0].clone()
    });
    own.steps
        .push(step("desk", Stop::member("src/stock.rs", "one")));
    own.ways_in = ways_in;
    let mut modules = FOLDERS.to_vec();
    modules.push("desk");
    let mut core = core(&modules);
    let reader = ReaderFacts {
        reader: ReaderId::Rust,
        facts: own,
    };
    core.flows = flows(&core.map, &[reader], &core.tree);
    core
}

fn known() -> Vec<WayInFact> {
    let way = |path: &str, runs: Option<&str>| WayInFact {
        app: name("crate:shop"),
        path: path.to_owned(),
        runs: runs.map(str::to_owned),
    };
    vec![
        way("src/desk.rs", Some("src/routes.rs")),
        way("src/routes.rs", None),
        // It puts no address into an app.
        way("src/report.rs", None),
    ]
}

#[test]
fn each_way_in_has_its_own_urls() {
    let core = two(known());
    let flow = &core.flows[0];
    let (desk, routes) = (own(flow, "desk.rs"), own(flow, "routes.rs"));
    assert_eq!((desk.column, routes.column), (Column::WayIn, Column::WayIn));
    assert_eq!(routes.lines[0], "3 URLs in 1 file");
    assert_eq!(desk.lines[..2], ["2 URLs in 1 file", "runs routes.rs too"]);
    assert_eq!(own(flow, "report.rs").column, Column::Helper);
    // All of them, one time each.
    assert!(flow.summary.starts_with("5 URLs in 2 files"));
    // No line says that the one runs the other.
    let is_pair =
        |from: &FlowBox, to: &FlowBox| flow.asks.contains(&(from.part.clone(), to.part.clone()));
    assert!(!is_pair(routes, desk) && !is_pair(desk, routes));
    assert!(is_pair(routes, own(flow, "orders.rs")));
    assert!(!is_pair(desk, own(flow, "orders.rs")));
}

#[test]
fn each_way_in_has_the_line_of_a_request() {
    let placed = drawn(&two(known()), None);
    assert_eq!(problems(&placed), Vec::<String>::new());
    let request = placed.request.as_ref().expect("the line of a request");
    let part = |name: &str| Some(crate::tests::name(name));
    assert_eq!(request.part, None);
    let others: Vec<_> = request.others.iter().map(|own| own.part.clone()).collect();
    assert_eq!(others.len(), 1);
    assert!([part("module:shop::desk"), part("module:shop::routes")].contains(&others[0]));
}

/// With no fact of the reader, the picture is the one of before.
#[test]
fn the_file_of_the_most_routes_is_the_way_in() {
    let core = two(Vec::new());
    let flow = &core.flows[0];
    assert_eq!(own(flow, "routes.rs").column, Column::WayIn);
    assert_eq!(own(flow, "desk.rs").column, Column::Answers);
}
