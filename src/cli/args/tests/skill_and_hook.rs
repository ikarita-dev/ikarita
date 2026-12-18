//! The arguments of `skill` and `hook` (10a, 10c).

use super::super::{Command, Parsed, Topic};
use super::{parsed, usage};

#[test]
fn the_options_of_skill() {
    let skill = |dir: Option<&str>, print, json| {
        Parsed::Run(Command::Skill {
            dir: dir.map(str::to_owned),
            print,
            json,
        })
    };
    assert_eq!(parsed(&["skill"]), skill(None, false, false));
    assert_eq!(
        parsed(&["skill", "--json", "--print"]),
        skill(None, true, true)
    );
    assert_eq!(
        parsed(&["skill", "--dir", "a b"]),
        skill(Some("a b"), false, false)
    );
    assert_eq!(
        parsed(&["skill", "--dir=-x", "--json"]),
        skill(Some("-x"), false, true)
    );
    assert_eq!(
        parsed(&["skill", "--dir", "--help"]),
        Parsed::Help(Topic::Skill)
    );
    let (message, json) = usage(&["skill", "--dir", "--json"]);
    assert!(
        message.starts_with("the option --dir needs a value."),
        "{message}"
    );
    assert!(json);
    let (message, _) = usage(&["skill", "--dir", "x", "--print"]);
    assert!(
        message.starts_with("--print cannot go with --dir."),
        "{message}"
    );
}

#[test]
fn hook_takes_each_word_and_never_gives_a_usage_error() {
    let hook = |words: &[&str], json| {
        Parsed::Run(Command::Hook {
            words: words.iter().map(|word| (*word).to_owned()).collect(),
            json,
        })
    };
    assert_eq!(
        parsed(&["hook", "pre-commit"]),
        hook(&["pre-commit"], false)
    );
    assert_eq!(
        parsed(&["hook", "post-merge", "0", "--json"]),
        hook(&["post-merge", "0"], true)
    );
    assert_eq!(
        parsed(&["hook", "--json", "nothing", "--unknown", "a", "b"]),
        hook(&["nothing", "--unknown", "a", "b"], true)
    );
    assert_eq!(parsed(&["hook"]), hook(&[], false));
    assert_eq!(parsed(&["hook", "--help"]), Parsed::Help(Topic::Hook));
    assert_eq!(parsed(&["help", "hook"]), Parsed::Help(Topic::Hook));
}
