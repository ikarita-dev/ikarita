//! The line from a library of the repository to a service that only the
//! App names (33a, D975), for an App of PHP and one of Next.js.

use ikarita_model::{FactKind, Map, Part, Role, StableName};

use super::super::data::{Tables, with_data};
use super::maps::{cake, uses};
use super::next::next;
use crate::levels::{Level, page_levels};
use crate::places::checks::problems;
use crate::places::places;
use crate::tests::name;

const SMTP: &str = "service:smtp";

/// One App: its map, its name, a file or a folder of it, and the kind of the
/// names of its libraries.
fn apps() -> [(Map, &'static str, &'static str, &'static str); 2] {
    [
        (cake(3), "php-app:.", "php-folder:src/Controller", "php-app"),
        (next(3), "js-app:.", "js-folder:app/rooms", "js-app"),
    ]
}

/// The App names the service and uses these libraries, which call it.
fn with_libraries((mut map, app, caller, kind): (Map, &str, &str, &str), all: &[&str]) -> Map {
    let copy = |from: &str, to: &str, role: Role| -> Part {
        let own = map.parts.iter().find(|part| part.name == name(from));
        let mut own = own.expect("a part").clone();
        own.name = name(to);
        own.role = role;
        own.parent = None;
        own.stations.clear();
        own.entry_points.clear();
        own.facts.clear();
        own
    };
    let mut service = copy(app, SMTP, Role::Outside);
    service.word = "e-mail server".to_owned();
    let libraries: Vec<Part> = all
        .iter()
        .map(|library| copy(app, &format!("{kind}:{library}"), Role::App))
        .collect();
    for library in &libraries {
        let library = library.name.as_str();
        let import = uses(caller, library, FactKind::Import, None);
        let calls = uses(library, SMTP, FactKind::Package, Some("a mailer"));
        map.relations.extend([import, calls]);
    }
    let names = uses(app, SMTP, FactKind::Package, Some("a mailer"));
    map.relations.push(names);
    map.parts.push(service);
    map.parts.extend(libraries);
    map.sort();
    map
}

fn level(map: &Map, app: &str, before: Option<&Map>) -> Level {
    let mut levels = with_data(page_levels(map, before), map, &Tables::new()).into_iter();
    let found = levels.find(|level| level.open == Some(name(app)));
    found.expect("the level of the App")
}

/// The lines to the service: where each one starts, its word, and if it
/// shows at rest and is a removed one.
fn lines(level: &Level) -> Vec<(&StableName, Option<&str>, bool, bool)> {
    let looks = &level.request.as_ref().expect("a request").lines;
    let lines = level.lines.iter().zip(looks);
    lines
        .filter(|(line, _)| line.to == name(SMTP))
        .map(|(line, look)| (&line.from, look.word.as_deref(), look.quiet, line.removed))
        .collect()
}

#[test]
fn a_library_has_the_line_to_the_service_that_the_app_only_names() {
    for own in apps() {
        let (app, kind) = (own.1, own.3);
        let map = with_libraries(own, &["packages/mail"]);
        let level = level(&map, app, None);
        let library = name(&format!("{kind}:packages/mail"));
        assert_eq!(
            lines(&level),
            [(&library, Some("sends e-mails"), false, false)]
        );
        let picture = places(&level.page_picture(&map, "shop"));
        assert_eq!(problems(&picture), Vec::<String>::new());
        let drawn = picture.lines.iter().find(|line| line.to == name(SMTP));
        assert!(!drawn.expect("the line").path.is_empty());
    }
}

#[test]
fn only_one_library_has_its_line_at_rest() {
    for own in apps() {
        let app = own.1;
        let map = with_libraries(own, &["packages/mail", "packages/news"]);
        let level = level(&map, app, None);
        let lines = lines(&level);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines.iter().filter(|line| !line.2).count(), 1);
    }
}

#[test]
fn a_call_of_the_app_itself_has_the_line() {
    for own in apps() {
        let (app, caller) = (own.1, own.2);
        let mut map = with_libraries(own, &["packages/mail"]);
        let call = uses(caller, SMTP, FactKind::Address, Some("smtp"));
        map.relations.push(call);
        map.sort();
        let level = level(&map, app, None);
        let is_library = |line: &&StableName| line.key() == "packages/mail";
        assert!(lines(&level).iter().all(|line| !is_library(&line.0)));
    }
}

#[test]
fn a_library_that_still_calls_the_service_is_no_change() {
    for own in apps() {
        let (app, caller) = (own.1, own.2);
        let library = with_libraries(own, &["packages/mail"]);
        let mut both = library.clone();
        let call = uses(caller, SMTP, FactKind::Address, Some("smtp"));
        both.relations.push(call);
        both.sort();
        // The App starts to call the service: the line of the library is
        // not a removed one.
        let after = level(&both, app, Some(&library));
        assert!(lines(&after).iter().all(|line| !line.3));
        // The App stops: the line of the library is not a new one.
        let after = level(&library, app, Some(&both));
        let mail = lines(&after);
        let mail = mail.iter().find(|line| line.0.key() == "packages/mail");
        let pair = (mail.expect("the line").0.clone(), name(SMTP));
        let before = &after.request.as_ref().expect("a request").before;
        assert!(before.contains(&pair));
    }
}
