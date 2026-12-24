//! The walk of 28a, "Where the content is shown": each rule on a made map.

use ikarita_model::{
    CONTENT_FOLDER, EntryPoint, FORMAT, Fact, FactKind, FactName, Found, Interface, Map, Page,
    Part, Place, Relation,
};

use super::add_shown_at;
use crate::tests::kinds::{CRATE, D1, MODULE, map_part};
use crate::tests::name;

const CONTENT: &str = "content-folder:content";

/// A map with the App `crate:web`, its files and the content folder.
struct Web(Map);

impl Web {
    fn new() -> Self {
        let mut content = map_part(
            CONTENT,
            &CONTENT_FOLDER,
            "content",
            None,
            Place::file("content/a.md"),
        );
        content.facts = vec![Fact {
            name: FactName::Files,
            value: "1 .md".to_owned(),
        }];
        let map = Map {
            format: FORMAT,
            parts: vec![content],
            relations: Vec::new(),
            not_looked_for: Vec::new(),
            left_out: Vec::new(),
            not_read: Vec::new(),
        };
        Web(map).app("crate:web")
    }

    fn push(mut self, part: Part) -> Self {
        self.0.parts.push(part);
        self
    }

    fn app(self, app: &str) -> Self {
        self.push(map_part(app, &CRATE, app, None, Place::file("a")))
    }

    /// A file of an App, with its pages and its routes (`GET /x`).
    fn file(self, app: &str, file: &str, labels: &[&str]) -> Self {
        let mut part = map_part(
            &format!("module:{file}"),
            &MODULE,
            file,
            Some(app),
            Place::file(file),
        );
        for label in labels {
            if let Some((interface, _)) = label.split_once(' ') {
                let interface = if interface == "tool" {
                    Interface::Mcp
                } else {
                    Interface::Rest
                };
                part.entry_points.push(EntryPoint {
                    page: None,
                    interface,
                    label: (*label).to_owned(),
                    pattern: "p".to_owned(),
                    place: Place::file(file),
                });
            } else {
                part.pages.push(Page {
                    label: (*label).to_owned(),
                    pattern: "p".to_owned(),
                    place: Place::file(file),
                });
            }
        }
        self.push(part)
    }

    fn uses(mut self, from: &str, to: &str, fact: FactKind) -> Self {
        let full = |text: &str| {
            if text.contains(':') {
                name(text)
            } else {
                name(&format!("module:{text}"))
            }
        };
        self.0.relations.push(Relation {
            from: full(from),
            to: full(to),
            exact: false,
            found: vec![Found {
                fact,
                place: Place::file("a"),
                name: None,
            }],
        });
        self
    }

    fn reads(self, from: &str) -> Self {
        self.uses(from, CONTENT, FactKind::ReadsFolder)
    }

    fn shown_at(mut self) -> Option<String> {
        add_shown_at(&mut self.0);
        self.0.parts[0]
            .facts
            .iter()
            .find(|fact| fact.name == FactName::ShownAt)
            .map(|fact| fact.value.clone())
    }
}

/// `lib` reads the folder, and each page imports it.
fn pages(labels: &[&str]) -> Web {
    let web = Web::new().file("crate:web", "lib", &[]).reads("lib");
    labels.iter().enumerate().fold(web, |web, (at, label)| {
        let file = format!("page{at}");
        web.file("crate:web", &file, &[label])
            .uses(&file, "lib", FactKind::Import)
    })
}

#[test]
fn the_nearest_first_then_the_byte_order_of_the_label() {
    let web = pages(&["/learn/[slug]", "GET /api/search", "/learn"])
        .file("crate:web", "card", &[])
        .uses("card", "lib", FactKind::Import)
        .file("crate:web", "home", &["/"])
        .uses("home", "card", FactKind::Import);
    assert_eq!(
        web.shown_at().as_deref(),
        Some("/learn, /learn/[slug], GET /api/search, /")
    );
}

#[test]
fn at_most_five_items_and_two_equal_labels_are_one() {
    assert_eq!(
        pages(&["/g", "/f", "/e", "/d", "/c", "/b", "/a", "/a"])
            .shown_at()
            .as_deref(),
        Some("/a, /b, /c, /d, /e, +2 more")
    );
    assert_eq!(
        pages(&["/e", "/d", "/c", "/b", "/a"]).shown_at().as_deref(),
        Some("/a, /b, /c, /d, /e")
    );
}

#[test]
fn a_part_that_reads_the_folder_and_has_a_page_is_the_only_one() {
    let web = Web::new()
        .file("crate:web", "page", &["/learn"])
        .reads("page")
        .file("crate:web", "other", &["/other"])
        .uses("other", "page", FactKind::Import);
    assert_eq!(web.shown_at().as_deref(), Some("/learn"));
}

/// A chain of files from the reader: the page is `steps` away.
fn chain(steps: usize) -> Web {
    let web = Web::new().file("crate:web", "f0", &[]).reads("f0");
    (1..=steps).fold(web, |web, at| {
        let file = format!("f{at}");
        let labels: &[&str] = if at == steps { &["/far"] } else { &[] };
        web.file("crate:web", &file, labels)
            .uses(&file, &format!("f{}", at - 1), FactKind::Import)
    })
}

#[test]
fn the_walk_has_six_steps() {
    assert_eq!(chain(6).shown_at().as_deref(), Some("/far"));
    assert_eq!(chain(7).shown_at(), None);
}

#[test]
fn a_cycle_ends() {
    let web = chain(2).uses("f0", "f1", FactKind::Import);
    assert_eq!(web.shown_at().as_deref(), Some("/far"));
    let web = Web::new()
        .file("crate:web", "a", &[])
        .file("crate:web", "b", &[])
        .reads("a")
        .uses("a", "b", FactKind::Import)
        .uses("b", "a", FactKind::Import);
    assert_eq!(web.shown_at(), None);
}

#[test]
fn only_a_relation_that_carries_the_content_is_followed() {
    for fact in [
        FactKind::Import,
        FactKind::UseLine,
        FactKind::Path,
        FactKind::GoImport,
        FactKind::Constant,
        FactKind::ClassName,
        FactKind::Calls,
    ] {
        let web = Web::new()
            .file("crate:web", "lib", &[])
            .reads("lib")
            .file("crate:web", "page", &["/a"])
            .uses("page", "lib", fact);
        assert_eq!(web.shown_at().as_deref(), Some("/a"), "{fact}");
    }
    for fact in [
        FactKind::PackageDependency,
        FactKind::CargoDependency,
        FactKind::ServedFolder,
        FactKind::Binding,
        FactKind::Package,
        FactKind::Runs,
        FactKind::Address,
        FactKind::ReadsFolder,
    ] {
        let web = Web::new()
            .file("crate:web", "lib", &[])
            .reads("lib")
            .file("crate:web", "page", &["/a"])
            .uses("page", "lib", fact);
        assert_eq!(web.shown_at(), None, "{fact}");
    }
}

/// A library App that reads the folder and a website that uses it by `fact`.
fn library(fact: FactKind) -> Web {
    Web::new()
        .app("crate:lessons")
        .file("crate:lessons", "index", &[])
        .reads("index")
        .file("crate:web", "page", &["/learn"])
        .uses("page", "crate:lessons", fact)
}

#[test]
fn an_import_of_an_app_itself_reaches_its_parts() {
    let web = library(FactKind::Import);
    assert_eq!(web.shown_at().as_deref(), Some("/learn"));
    // A call of a path with no known route proves nothing.
    assert_eq!(library(FactKind::Calls).shown_at(), None);
    assert_eq!(library(FactKind::PackageDependency).shown_at(), None);
}

#[test]
fn a_page_that_is_a_file_and_a_tool_are_no_route_and_do_not_stop_the_walk() {
    let web = Web::new()
        .file("crate:web", "lib", &[])
        .reads("lib")
        .file(
            "crate:web",
            "view",
            &["orders/show.html.erb", "tool search"],
        )
        .uses("view", "lib", FactKind::Import)
        .file("crate:web", "controller", &["GET /faqs"])
        .uses("controller", "view", FactKind::Constant);
    assert_eq!(web.shown_at().as_deref(), Some("GET /faqs"));
}

#[test]
fn a_data_store_and_a_folder_that_no_page_shows_have_no_fact() {
    let web = Web::new().file("crate:web", "cli", &[]).reads("cli");
    assert_eq!(web.shown_at(), None);
    let mut map = pages(&["/a"]).0;
    map.parts
        .push(map_part("d1:db", &D1, "db", None, Place::line("w", 1)));
    map.relations.push(Relation {
        from: name("module:lib"),
        to: name("d1:db"),
        exact: true,
        found: Vec::new(),
    });
    add_shown_at(&mut map);
    assert!(map.parts.last().is_some_and(|part| part.facts.is_empty()));
}
