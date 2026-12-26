use ikarita_model::{
    Comments, EntryPoint, FactKind, Facts, FunctionLines, Interface, Place, ReaderId, Role,
    RouteStart, StepFact, Stop, TableAccess, TableFact, Unread, WayLimits,
};

use super::{Addresses, Differs, addresses, differs, plain};
use crate::build::CoreMap;
use crate::code_text::CommentReader;
use crate::reach::{WayUse, reach};
use crate::run::ReaderFacts;
use crate::source::FileBytes;
use crate::tests::maps::MapMaker;

/// The code of `sign_in` and of `limit`, which it runs.
pub(crate) const CODE: &str =
    "fn sign_in() {\n    limit();\n    answer(200)\n}\n\nfn limit() {\n    write(1)\n}\n";

struct OneFile(String);

impl FileBytes for OneFile {
    fn bytes(&self, _: &str) -> std::io::Result<Vec<u8>> {
        Ok(self.0.clone().into_bytes())
    }
}

/// Each line that starts with `//` is a comment.
impl CommentReader for OneFile {
    fn comments(&self, paths: &[String]) -> Vec<Option<Comments>> {
        let mut found = Comments::default();
        let mut at = 0;
        for line in self.0.split_inclusive('\n') {
            if let Some(start) = line.find("//") {
                found.comments.push(at + start..at + line.trim_end().len());
            }
            at += line.len();
        }
        paths.iter().map(|_| Some(found.clone())).collect()
    }
}

/// The addresses of `made`.
fn app(code: &str, labels: &[&str], tables: &[&str], service: bool) -> Addresses {
    ways(&made(code, labels, tables, service), code, &[])
}

/// The addresses of a map with this code, with each function of `whole`.
pub(crate) fn ways(made: &CoreMap, code: &str, whole: &[&str]) -> Addresses {
    let file = OneFile(code.to_owned());
    let whole = whole.iter().map(|path| (*path).to_owned()).collect();
    addresses(made, &file, &file, &whole).expect("the addresses")
}

/// The map of an app with this code. Each route of `labels` runs
/// `sign_in`; `limit` writes each table of `tables`.
pub(crate) fn made(code: &str, labels: &[&str], tables: &[&str], service: bool) -> CoreMap {
    let mut map = MapMaker::new()
        .tops(&["crate:a", "r2:mail"])
        .uses("crate:a", "r2:mail", FactKind::Binding)
        .with("crate:a", |part| {
            let entry = |label: &&str| EntryPoint {
                interface: Interface::Rest,
                label: (*label).to_owned(),
                place: Place::file("a.rs"),
                pattern: "axum-route".to_owned(),
                page: None,
            };
            part.entry_points = labels.iter().map(entry).collect();
        })
        .build();
    let line_of = |text: &str| -> u32 {
        let at = code.lines().position(|line| line.contains(text));
        u32::try_from(at.expect("a line")).expect("small") + 1
    };
    let lines = |name: &str| -> (Stop, u32, u32) {
        let first = line_of(&format!("fn {name}("));
        let end = code
            .lines()
            .skip(first as usize)
            .position(|line| line == "}");
        let end = u32::try_from(end.expect("an end")).expect("small");
        (Stop::member("a.rs", name), first, first + end + 1)
    };
    let (sign_in, limit) = (lines("sign_in"), lines("limit"));
    map.parts[1].role = Role::Outside;
    let inside = if service { limit.1 + 1 } else { 0 };
    map.relations[0].found[0].place = Place::line("a.rs", inside);
    let function = |own: &(Stop, u32, u32), name: &str| FunctionLines {
        at: own.0.clone(),
        name: name.to_owned(),
        first: own.1,
        last: own.2,
    };
    let start = |label: &&str| RouteStart {
        owner: map.parts[0].name.clone(),
        label: (*label).to_owned(),
        place: Place::line("routes.rs", 3),
        way_in: "routes.rs".to_owned(),
        through: Vec::new(),
        to: Some(sign_in.0.clone()),
    };
    let table = |name: &&str| TableFact {
        from: limit.0.clone(),
        table: (*name).to_owned(),
        access: TableAccess::Write,
        sure: true,
        place: Place::line("a.rs", limit.1 + 1),
    };
    let facts = Facts {
        starts: labels.iter().map(start).collect(),
        steps: vec![StepFact {
            from: sign_in.0.clone(),
            to: limit.0.clone(),
            sure: true,
        }],
        tables: tables.iter().map(table).collect(),
        functions: vec![
            function(&sign_in, "http::sign_in"),
            function(&limit, "http::limit"),
        ],
        way_limits: Some(WayLimits::default()),
        ..Facts::default()
    };
    let reader = ReaderId::Rust;
    let reach = reach(&map, &[ReaderFacts { reader, facts }]);
    CoreMap {
        map,
        contents: Vec::new(),
        tree: Default::default(),
        reach,
        from_files: Vec::new(),
        unread: Vec::new(),
        flows: Vec::new(),
        tables: Default::default(),
        tables_made: Vec::new(),
        work: Default::default(),
    }
}

fn between(before: &Addresses, after: &Addresses) -> Differs {
    differs(before, after)
}

const SIGN_IN: &[&str] = &["POST /sign_in"];

#[test]
fn a_new_table_and_a_new_service_are_new_and_in_the_other_direction_no_longer() {
    let before = app(CODE, SIGN_IN, &["users"], false);
    let after = app(CODE, SIGN_IN, &["users", "limits"], true);
    let found = between(&before, &after);
    let [own] = &found.changed[..] else {
        panic!("{found:?}")
    };
    assert_eq!(own.label, "POST /sign_in");
    let what: Vec<_> = own.new.iter().map(|used| &used.what).collect();
    assert_eq!(what[0], &WayUse::Writes("limits".to_owned()));
    assert!(matches!(what[1], WayUse::Calls(_)));
    assert_eq!(own.new[0].paths, ["a.rs"]);
    // A person reads the words of the service, not its stable name.
    assert!(own.new[1].label.is_some());
    assert_eq!((what.len(), own.no_longer.len()), (2, 0));
    let back = between(&after, &before);
    assert_eq!(back.changed[0].no_longer.len(), 2);
    assert!(back.changed[0].new.is_empty() && back.same_way.is_empty());
}

#[test]
fn a_function_that_only_moved_or_got_a_comment_is_no_change() {
    let before = app(CODE, SIGN_IN, &["users"], false);
    let (first, second) = CODE.split_once("\n\n").expect("two functions");
    let moved = format!("// The rules.\n\n\n{second}\n{first}\n");
    let comment = CODE.replace(
        "    limit();",
        "    // First the limit.\n\n    limit(); // now",
    );
    for code in [&moved, &comment] {
        let found = between(&before, &app(code, SIGN_IN, &["users"], false));
        assert!(found.follows);
        assert_eq!(
            found,
            Differs {
                follows: true,
                ..Differs::default()
            },
            "{code}"
        );
    }
}

#[test]
fn a_changed_rule_with_the_same_tables_has_the_name_of_its_function() {
    let before = app(CODE, SIGN_IN, &["users"], false);
    let code = CODE.replace("write(1)", "write(2)");
    let found = between(&before, &app(&code, SIGN_IN, &["users"], false));
    assert!(found.changed.is_empty());
    let [own] = &found.same_way[0].functions[..] else {
        panic!("{found:?}")
    };
    assert_eq!((&*own.name, &*own.path), ("http::limit", "a.rs"));
}

#[test]
fn an_address_is_new_or_not_found_and_another_name_of_a_parameter_is_no_change() {
    let before = app(CODE, &["GET /books/:id", "GET /old"], &["books"], false);
    let after = app(CODE, &["GET /books/{book}", "GET /new"], &["books"], false);
    let found = between(&before, &after);
    let labels = |all: &[(ikarita_model::StableName, String)]| -> Vec<String> {
        all.iter().map(|(_, label)| label.clone()).collect()
    };
    assert_eq!(labels(&found.new), ["GET /new"]);
    assert_eq!(labels(&found.not_found), ["GET /old"]);
    assert!(found.changed.is_empty() && found.same_way.is_empty());
}

#[test]
fn a_map_that_follows_no_address_says_so() {
    let none = Addresses::default();
    assert!(!between(&none, &none).follows);
    assert!(between(&none, &app(CODE, SIGN_IN, &[], false)).follows);
}

#[test]
fn an_address_has_no_names_of_its_parameters() {
    for (label, own) in [
        ("GET /a/{id}", "GET /a/{}"),
        ("GET /a/{id:[0-9]+}/b", "GET /a/{}/b"),
        ("GET /a/:id/b", "GET /a/{}/b"),
        ("GET /a/{id?}", "GET /a/{}?"),
        ("ANY /a/{*rest}", "ANY /a/{*}"),
        ("GET /a:b", "GET /a:b"),
        ("GET /a/{", "GET /a/{"),
    ] {
        assert_eq!(plain(label), own);
    }
}

/// A broken manifest hides addresses and tables at one point (D1013).
#[test]
fn an_address_or_a_table_of_a_file_that_cannot_be_read_is_not_gone_and_not_new() {
    let whole = app(CODE, &["POST /in", "GET /old"], &["users", "books"], false);
    let mut broken = app(CODE, &["POST /in"], &["users"], false);
    broken.unread = vec![Unread::because("books/Cargo.toml", Some(3), "x")];
    let broke = between(&whole, &broken);
    assert!(broke.changed.is_empty() && broke.not_found.is_empty());
    assert_eq!(broke.unread_after, broken.unread);
    let repaired = between(&broken, &whole);
    assert!(repaired.changed.is_empty() && repaired.new.is_empty());
    assert_eq!(repaired.unread_before, broken.unread);
    // What the point with the file has, and the other one has not, is sure.
    assert_eq!(between(&app(CODE, &[], &[], false), &broken).new.len(), 1);
    let both = between(&broken, &broken);
    assert!(both.unread_before.is_empty() && both.unread_after.is_empty());
}
