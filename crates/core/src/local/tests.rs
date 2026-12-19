//! The line from a local address to the program on its port (D441).

use ikarita_model::{
    FactKind, Facts, ListenFact, LocalCallFact, Place, ReaderId, UsesTarget,
};

use super::join_local;
use crate::run::ReaderFacts;
use crate::tests::name;

fn call(port: u16, variable: Option<&str>) -> LocalCallFact {
    LocalCallFact {
        from: name("ruby-file:app/lib/planner.rb"),
        port,
        address: format!("http://127.0.0.1:{port}"),
        variable: variable.map(str::to_owned),
        place: Place::line("app/lib/planner.rb", 3),
    }
}

fn listen(app: &str, port: u16) -> ListenFact {
    ListenFact {
        app: name(app),
        port,
    }
}

fn all(calls: Vec<LocalCallFact>, listens: Vec<ListenFact>) -> Vec<ReaderFacts> {
    vec![
        ReaderFacts {
            reader: ReaderId::Js,
            facts: Facts {
                listens,
                ..Facts::default()
            },
        },
        ReaderFacts {
            reader: ReaderId::Ruby,
            facts: Facts {
                local_calls: calls,
                ..Facts::default()
            },
        },
    ]
}

#[test]
fn a_local_address_reaches_the_one_program_on_its_port() {
    let mut facts = all(
        vec![call(4100, Some("PLANNER_URL")), call(5000, None)],
        vec![listen("js-app:.", 4100), listen("js-app:tools", 6000)],
    );
    join_local(&mut facts);
    let uses = &facts[1].facts.uses;
    assert_eq!(uses.len(), 1);
    assert_eq!(uses[0].from, name("ruby-file:app/lib/planner.rb"));
    assert_eq!(uses[0].target, UsesTarget::Part(name("js-app:.")));
    assert_eq!(uses[0].fact, FactKind::Address);
    assert_eq!(
        uses[0].name.as_deref(),
        Some("PLANNER_URL, default http://127.0.0.1:4100")
    );
    assert!(facts[1].facts.local_calls.is_empty());
}

#[test]
fn no_line_when_two_programs_listen_on_the_port() {
    let mut facts = all(
        vec![call(4100, None)],
        vec![listen("js-app:.", 4100), listen("js-app:tools", 4100)],
    );
    join_local(&mut facts);
    assert!(facts[1].facts.uses.is_empty());
}
