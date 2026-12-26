//! Tests of what a way asks, of its gaps, its nearest tables and the functions before a service (35c).

use ikarita_model::GapKind;

use super::*;

/// The function `send` of `d.php`, which `one` of the example asks.
fn asked(facts: &mut Facts, sure: bool, through: Option<&str>) -> Stop {
    let send = Stop::member("d.php", "send");
    facts.functions.push(function(&send, "send", 3, 9));
    facts.asks.push(AskFact {
        from: Stop::member("a.php", "one"),
        to: send.clone(),
        sure,
        place: at("a.php", 13),
        through: through.map(str::to_owned),
    });
    send
}

fn use_of(reach: &Reach, path: &str, name: &str, line: u32, what: WayUse) -> (Vec<u32>, Vec<u32>) {
    let mut functions = reach.ways[path].functions.iter();
    let own = functions.find(|((_, own), _)| own == name);
    let own = own.and_then(|(_, own)| own.uses.get(&(line, what)));
    own.map_or_else(Default::default, |own| {
        (own.sure.clone(), own.approximate.clone())
    })
}

#[test]
fn the_asked_code_has_its_own_number_and_not_the_tables_of_the_address() {
    let (_, reach) = example_with(|facts| {
        let send = asked(facts, false, Some("Sign In"));
        let write = TableAccess::Write;
        facts
            .tables
            .push(table(&send, "links", write, at("d.php", 5)));
    });
    // The three addresses have 0, 1 and 2.
    assert_eq!(reach.pieces, [Some("Sign In".to_owned())]);
    let ask = use_of(&reach, "a.php", "A::one", 13, WayUse::Asks(3));
    assert_eq!(ask, (vec![], vec![1]));
    let links = WayUse::Writes("links".to_owned());
    let own = use_of(&reach, "d.php", "send", 5, links);
    assert_eq!(own, (vec![3], vec![]));
    assert_eq!(
        reach.ways["d.php"].functions[&(3, "send".to_owned())].answers,
        [3]
    );
}

#[test]
fn code_that_asks_itself_ends_and_an_unknown_function_has_no_number() {
    let (_, reach) = example_with(|facts| {
        let send = asked(facts, true, None);
        let ask = |from: &Stop, to: &Stop| AskFact {
            from: from.clone(),
            to: to.clone(),
            sure: true,
            place: at("d.php", 6),
            through: None,
        };
        facts.asks.push(ask(&send, &send));
        facts
            .asks
            .push(ask(&send, &Stop::member("d.php", "nobody")));
    });
    assert_eq!(reach.pieces, [None]);
    let uses = &reach.ways["d.php"].functions[&(3, "send".to_owned())].uses;
    assert!(uses.is_empty());
}

#[test]
fn an_asked_address_keeps_the_number_of_the_address() {
    let (_, reach) = example_with(|facts| {
        facts.asks.push(AskFact {
            from: Stop::member("a.php", "one"),
            to: Stop::member("a.php", "two"),
            sure: true,
            place: at("a.php", 13),
            through: None,
        });
    });
    assert!(reach.pieces.is_empty());
    let ask = use_of(&reach, "a.php", "A::one", 13, WayUse::Asks(2));
    assert_eq!(ask, (vec![1], vec![]));
}

#[test]
fn a_package_is_a_gap_only_when_it_uses_something_outside() {
    let gap = |package: &str| {
        let package = ikarita_model::StableName::from_text(package);
        let (_, reach) = example_with(|facts| {
            facts.gaps.push(GapFact {
                kind: GapKind::Each,
                from: Stop::member("a.php", "one"),
                place: at("a.php", 14),
                text: "A gap.".to_owned(),
                packages: vec![package],
            });
        });
        use_of(
            &reach,
            "a.php",
            "A::one",
            14,
            WayUse::Gap(GapKind::Each, "A gap.".to_owned()),
        )
    };
    // `crate:a` uses the service; no part has the other name.
    assert_eq!(gap("crate:a"), (vec![1], vec![]));
    assert_eq!(gap("crate:other"), (vec![], vec![]));
}

#[test]
fn a_long_list_has_its_nearest_tables() {
    let (_, reach) = example_with(|facts| {
        facts.way_limits = Some(WayLimits {
            nearest: true,
            ..WayLimits::default()
        });
        let help = Stop::member("b.php", "help");
        let one = Stop::member("a.php", "one");
        let read = TableAccess::Read;
        for (index, name) in ["a", "b", "c", "d", "e", "f"].into_iter().enumerate() {
            let line = 5 + u32::from(index > 2);
            facts
                .tables
                .push(table(&help, name, read, at("b.php", line)));
        }
        facts.tables.push(table(&one, "z", read, at("a.php", 11)));
    });
    let near = |path: &str, name: &str| -> Vec<String> {
        let mut functions = reach.ways[path].functions.iter();
        let own = functions.find(|((_, own), _)| own == name).expect("it").1;
        let near = own.uses.iter().filter(|(_, own)| own.nearest.contains(&1));
        near.map(|((_, what), _)| format!("{what:?}")).collect()
    };
    // `z` is one step away; five of the seven others follow it by name.
    assert_eq!(near("a.php", "A::one"), ["Reads(\"z\")"]);
    assert_eq!(near("b.php", "B::help").len(), 5);
}

#[test]
fn a_service_of_an_import_belongs_to_the_function_that_uses_it() {
    let (_, reach) = example_with(|facts| {
        facts.way_limits = Some(WayLimits {
            nearest: true,
            ..WayLimits::default()
        });
        facts.import_uses.push(ImportUse {
            import: at("c.php", 2),
            from: Stop::member("b.php", "hook"),
            sure: Some(true),
            line: 9,
        });
        facts.steps.push(StepFact {
            from: Stop::member("b.php", "help"),
            to: Stop::member("b.php", "hook"),
            sure: true,
        });
    });
    let calls = &reach.ways["b.php"].functions[&(8, "B::hook".to_owned())].uses;
    let mail = calls
        .iter()
        .find(|((_, what), _)| matches!(what, WayUse::Calls(_)));
    assert_eq!(mail.expect("the service").1.sure, [1, 2]);
    // The function between the address and the service.
    let help = &reach.ways["b.php"].functions[&(5, "B::help".to_owned())].uses;
    let through = help
        .keys()
        .any(|(_, what)| matches!(what, WayUse::Through(1, _)));
    assert!(through, "{help:?}");
}
