//! The join of the hosted Apps (D423), from facts made in the test.

use ikarita_model::{
    FactKind, Facts, FolderWord, LeftOutReason, PackageFact, PartFact, PartKind, Place, ReaderId,
    Role, UsesFact, UsesTarget,
};

use super::join_hosted;
use crate::run::ReaderFacts;
use crate::tests::{folder, name, part, strings};

const RUBY_APP: PartKind = PartKind::new("ruby-app", Role::App, "Rails app");
const RUBY_FOLDER: PartKind = PartKind::new("ruby-folder", Role::Inside, "folder");
const RUBY_FILE: PartKind = PartKind::new("ruby-file", Role::Inside, "Ruby file");
const JS_APP: PartKind = PartKind::new("js-app", Role::App, "Node.js program");
const JS_FOLDER: PartKind = PartKind::new("js-folder", Role::Inside, "folder");
const JS_FILE: PartKind = PartKind::new("js-file", Role::Inside, "JavaScript file");

fn child(stable_name: &str, kind: &PartKind, parent: &str, path: &str) -> PartFact {
    let mut part = part(stable_name, kind, path);
    part.parent = Some(name(parent));
    if kind.value.ends_with("-folder") || kind.role == Role::App {
        part.folder = Some(folder(path));
    } else {
        part.own_files = strings(&[path]);
    }
    part
}

fn app(stable_name: &str, kind: &PartKind, path: &str, manifest: &str) -> PartFact {
    let mut part = part(stable_name, kind, manifest);
    part.folder = Some(folder(path));
    part.own_files = strings(&[manifest]);
    part
}

/// A Rails app at the root with `app/models/order.rb`.
fn ruby(hosts: bool) -> Facts {
    let mut rails = app("ruby-app:.", &RUBY_APP, ".", "Gemfile");
    rails.tags = strings(&["rails"]);
    Facts {
        parts: vec![
            rails,
            child("ruby-folder:app", &RUBY_FOLDER, "ruby-app:.", "app"),
            child(
                "ruby-folder:app/models",
                &RUBY_FOLDER,
                "ruby-folder:app",
                "app/models",
            ),
            child(
                "ruby-file:app/models/order.rb",
                &RUBY_FILE,
                "ruby-folder:app/models",
                "app/models/order.rb",
            ),
        ],
        hosts: if hosts {
            vec![name("ruby-app:.")]
        } else {
            Vec::new()
        },
        ..Facts::default()
    }
}

fn uses(from: &str, to: &str) -> UsesFact {
    UsesFact {
        from: name(from),
        target: UsesTarget::Part(name(to)),
        fact: FactKind::Import,
        name: None,
        place: Place::line("app/javascript/application.js", 1),
    }
}

/// A package at the root that builds `app/javascript`, and a folder
/// `tools` of it.
fn js(joins: bool) -> Facts {
    let mut package = app("js-app:.", &JS_APP, ".", "package.json");
    package.tags = strings(&["@hotwired/stimulus"]);
    package.left_out = vec![(LeftOutReason::Minified, 2)];
    Facts {
        parts: vec![
            package,
            child("js-folder:app", &JS_FOLDER, "js-app:.", "app"),
            child(
                "js-folder:app/javascript",
                &JS_FOLDER,
                "js-folder:app",
                "app/javascript",
            ),
            child(
                "js-file:app/javascript/application.js",
                &JS_FILE,
                "js-folder:app/javascript",
                "app/javascript/application.js",
            ),
            child("js-folder:tools", &JS_FOLDER, "js-app:.", "tools"),
            child(
                "js-file:tools/build.js",
                &JS_FILE,
                "js-folder:tools",
                "tools/build.js",
            ),
        ],
        uses: vec![uses(
            "js-file:app/javascript/application.js",
            "js-folder:tools",
        )],
        packages: vec![PackageFact {
            from: name("js-app:."),
            ecosystem: ikarita_model::Ecosystem::Npm,
            name: "@twilio/voice-sdk".to_owned(),
            package: "@twilio/voice-sdk".to_owned(),
            version: None,
            manifest: "package.json".to_owned(),
            variants: Vec::new(),
            declared: true,
            schema: None,
            by_default: false,
            place: Place::line("package.json", 9),
        }],
        joins: if joins {
            vec![name("js-app:.")]
        } else {
            Vec::new()
        },
        ..Facts::default()
    }
}

fn all(ruby: Facts, js: Facts) -> Vec<ReaderFacts> {
    vec![
        ReaderFacts {
            reader: ReaderId::Js,
            facts: js,
        },
        ReaderFacts {
            reader: ReaderId::Ruby,
            facts: ruby,
        },
    ]
}

fn find<'a>(all: &'a [ReaderFacts], stable_name: &str) -> Option<&'a PartFact> {
    all.iter()
        .flat_map(|facts| &facts.facts.parts)
        .find(|part| part.name.as_str() == stable_name)
}

fn parent(all: &[ReaderFacts], stable_name: &str) -> Option<String> {
    find(all, stable_name)
        .and_then(|part| part.parent.as_ref())
        .map(|parent| parent.as_str().to_owned())
}

#[test]
fn a_package_that_only_builds_the_browser_code_goes_into_the_rails_app() {
    let mut all = all(ruby(true), js(true));
    join_hosted(&mut all);
    assert!(find(&all, "js-app:.").is_none());
    // The folder `app` of the package is the folder `app` of Rails.
    assert!(find(&all, "js-folder:app").is_none());
    assert_eq!(
        parent(&all, "js-folder:app/javascript").as_deref(),
        Some("ruby-folder:app")
    );
    assert_eq!(
        parent(&all, "js-folder:tools").as_deref(),
        Some("ruby-app:.")
    );
    let rails = find(&all, "ruby-app:.").unwrap();
    assert_eq!(rails.tags, strings(&["@hotwired/stimulus", "rails"]));
    assert_eq!(rails.own_files, strings(&["Gemfile", "package.json"]));
    assert_eq!(rails.left_out, vec![(LeftOutReason::Minified, 2)]);
    let js = &all[0].facts;
    assert!(js.joins.is_empty());
    assert_eq!(js.packages[0].from, name("ruby-app:."));
    assert_eq!(js.uses[0].target, UsesTarget::Part(name("js-folder:tools")));
}

#[test]
fn the_names_of_the_removed_parts_go_to_the_parts_that_took_them() {
    let mut js = js(true);
    js.uses = vec![uses(
        "js-file:app/javascript/application.js",
        "js-folder:app",
    )];
    let mut all = all(ruby(true), js);
    join_hosted(&mut all);
    assert_eq!(
        all[0].facts.uses[0].target,
        UsesTarget::Part(name("ruby-folder:app"))
    );
}

#[test]
fn an_app_with_no_host_stays() {
    for (hosts, joins) in [(false, true), (true, false)] {
        let mut all = all(ruby(hosts), js(joins));
        join_hosted(&mut all);
        assert!(find(&all, "js-app:.").is_some(), "{hosts} {joins}");
        assert_eq!(parent(&all, "js-folder:app").as_deref(), Some("js-app:."));
    }
}

#[test]
fn an_app_in_a_folder_below_the_host_goes_under_its_deepest_folder() {
    // The browser code of importmap: an App in `app/javascript` with one
    // folder that holds its files.
    let js = Facts {
        parts: vec![
            app(
                "js-app:app/javascript",
                &JS_APP,
                "app/javascript",
                "config/importmap.rb",
            ),
            child(
                "js-folder:app/javascript",
                &JS_FOLDER,
                "js-app:app/javascript",
                "app/javascript",
            ),
        ],
        joins: vec![name("js-app:app/javascript")],
        ..Facts::default()
    };
    let mut all = all(ruby(true), js);
    join_hosted(&mut all);
    assert!(find(&all, "js-app:app/javascript").is_none());
    assert_eq!(
        parent(&all, "js-folder:app/javascript").as_deref(),
        Some("ruby-folder:app")
    );
    assert!(
        find(&all, "ruby-app:.")
            .unwrap()
            .own_files
            .contains(&"config/importmap.rb".to_owned())
    );
}

#[test]
fn a_moved_folder_takes_the_word_that_the_host_gives_its_folder() {
    // A service worker in `app/views`, which holds no Ruby file (D431).
    let mut js = js(true);
    js.parts.push(child(
        "js-folder:app/views",
        &JS_FOLDER,
        "js-folder:app",
        "app/views",
    ));
    let mut ruby = ruby(true);
    ruby.folder_words = vec![FolderWord {
        folder: "app/views".to_owned(),
        word: "Rails views".to_owned(),
    }];
    let mut all = all(ruby, js);
    join_hosted(&mut all);
    let views = find(&all, "js-folder:app/views").unwrap();
    assert_eq!(views.word, "Rails views");
    assert_eq!(find(&all, "js-folder:tools").unwrap().word, "folder");
}

/// A program in the folder of a Rails app is a part inside it, with its
/// own parts (D440); a program in another folder stays an App.
#[test]
fn a_program_in_the_folder_of_a_rails_app_is_a_part_inside_it() {
    let mut program = js(false);
    program.inside = vec![name("js-app:.")];
    let mut facts = all(ruby(true), program);
    join_hosted(&mut facts);
    let parent = |name_of: &str| {
        let part = facts[0]
            .facts
            .parts
            .iter()
            .find(|part| part.name == name(name_of));
        part.and_then(|part| part.parent.clone())
            .map(|parent| parent.as_str().to_owned())
    };
    assert_eq!(parent("js-app:."), Some("ruby-app:.".to_owned()));
    assert_eq!(parent("js-folder:tools"), Some("js-app:.".to_owned()));
    assert_eq!(facts[0].facts.parts[0].role, Role::Inside);
    // The left out files of the program count for the Rails app (02a).
    assert!(facts[0].facts.parts[0].left_out.is_empty());
    let rails = facts[1]
        .facts
        .parts
        .iter()
        .find(|part| part.name == name("ruby-app:."));
    assert_eq!(
        rails.map(|part| part.left_out.clone()),
        Some(vec![(LeftOutReason::Minified, 2)])
    );
    assert!(facts[0].facts.inside.is_empty());
    let mut program = js(false);
    program.inside = vec![name("js-app:.")];
    program.parts[0].folder = Some(folder("agent"));
    let mut facts = all(ruby(true), program);
    join_hosted(&mut facts);
    assert_eq!(facts[0].facts.parts[0].parent, None);
}
