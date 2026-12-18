//! The arguments (10a): the commands, the help, the version and each
//! usage error.

use super::{Command, Parsed, Topic, parse};

fn parsed(args: &[&str]) -> Parsed {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    parse(&args)
}

/// The message of a usage error, and if it is JSON.
fn usage(args: &[&str]) -> (String, bool) {
    match parsed(args) {
        Parsed::Usage { error, json } => {
            assert_eq!(error.code, "usage");
            (error.message, json)
        }
        other => panic!("not a usage error: {other:?}"),
    }
}

#[test]
fn the_help_of_the_tool() {
    for args in [
        &[][..],
        &["--help"],
        &["-h"],
        &["help"],
        &["help", "--help"],
        &["--version", "-h"],
        &["nonsense", "--help"],
    ] {
        assert_eq!(parsed(args), Parsed::Help(Topic::Tool), "{args:?}");
    }
}

#[test]
fn the_help_of_a_command_wins_over_each_other_argument() {
    for args in [
        &["map", "--help"][..],
        &["map", "-h"],
        &["help", "map"],
        &["map", "--bogus", "--help"],
        &["map", "--json", "--json", "-h"],
        &["map", "extra", "--help"],
    ] {
        assert_eq!(parsed(args), Parsed::Help(Topic::Map), "{args:?}");
    }
    assert_eq!(parsed(&["check", "--help"]), Parsed::Help(Topic::Check));
    assert_eq!(parsed(&["help", "check"]), Parsed::Help(Topic::Check));
}

#[test]
fn the_version() {
    assert_eq!(parsed(&["--version"]), Parsed::Version);
}

#[test]
fn the_options_in_any_order() {
    let map = |dry_run, json| {
        Parsed::Run(Command::Map {
            dry_run,
            no_skill: false,
            json,
        })
    };
    assert_eq!(parsed(&["map"]), map(false, false));
    assert_eq!(
        parsed(&["map", "--no-skill", "--dry-run"]),
        Parsed::Run(Command::Map {
            dry_run: true,
            no_skill: true,
            json: false,
        })
    );
    assert_eq!(parsed(&["map", "--json", "--dry-run"]), map(true, true));
    assert_eq!(parsed(&["map", "--dry-run", "--json"]), map(true, true));
    assert_eq!(parsed(&["map", "--dry-run", "--"]), map(true, false));
    assert_eq!(
        parsed(&["check", "--json"]),
        Parsed::Run(Command::Check { json: true })
    );
}

#[test]
fn each_usage_error() {
    let cases: &[(&[&str], &str, bool)] = &[
        (
            &["mapp"],
            "unknown command 'mapp'. The commands are map, check, open, share, unshare, skill and hooks. Run \"ikarita --help\".",
            false,
        ),
        (
            &["--json"],
            "unknown command '--json'. The commands are map, check, open, share, unshare, skill and hooks. Run \"ikarita --help\".",
            true,
        ),
        (
            &["help", "nothing"],
            "unknown command 'nothing'. The commands are map, check, open, share, unshare, skill and hooks. Run \"ikarita --help\".",
            false,
        ),
        (
            &["map", "--bogus"],
            "unknown option '--bogus' for \"ikarita map\". Run \"ikarita map --help\".",
            false,
        ),
        (
            &["check", "--dry-run", "--json"],
            "unknown option '--dry-run' for \"ikarita check\". Run \"ikarita check --help\".",
            true,
        ),
        (
            &["map", "--since=HEAD"],
            "unknown option '--since' for \"ikarita map\". Run \"ikarita map --help\".",
            false,
        ),
        (
            &["map", "--json=yes"],
            "unknown option '--json=yes' for \"ikarita map\". Run \"ikarita map --help\".",
            false,
        ),
        (
            &["map", "-x"],
            "unknown option '-x' for \"ikarita map\". Run \"ikarita map --help\".",
            false,
        ),
        (
            &["map", "--json", "--json"],
            "the option --json is given two times. Give it one time.",
            true,
        ),
        (
            &["map", "view=change"],
            "\"ikarita map\" takes no argument and got 'view=change'. Run \"ikarita map --help\".",
            false,
        ),
        (
            &["check", "--", "--help"],
            "\"ikarita check\" takes no argument and got '--help'. Run \"ikarita check --help\".",
            false,
        ),
        (
            &["map", "-"],
            "\"ikarita map\" takes no argument and got '-'. Run \"ikarita map --help\".",
            false,
        ),
    ];
    for (args, message, json) in cases {
        assert_eq!(usage(args), ((*message).to_owned(), *json), "{args:?}");
    }
}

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

#[test]
fn open_takes_one_position_and_its_options() {
    let open = |position: Option<&str>, since: Option<&str>, out: Option<&str>, json| {
        Parsed::Run(Command::Open {
            position: position.map(str::to_owned),
            since: since.map(str::to_owned),
            out: out.map(str::to_owned),
            service: None,
            json,
        })
    };
    assert_eq!(parsed(&["open"]), open(None, None, None, false));
    assert_eq!(
        parsed(&["open", "--service", "http://localhost:8787"]),
        Parsed::Run(Command::Open {
            position: None,
            since: None,
            out: None,
            service: Some("http://localhost:8787".to_owned()),
            json: false,
        })
    );
    assert_eq!(
        usage(&[
            "open",
            "--out",
            "map.html",
            "--service",
            "https://a.example"
        ])
        .0,
        "--service cannot go with --out. Run \"ikarita open --help\"."
    );
    assert_eq!(
        parsed(&["open", "view=change", "--since", "main", "--json"]),
        open(Some("view=change"), Some("main"), None, true)
    );
    assert_eq!(
        parsed(&["open", "--out=map.html", "--", "sel=a"]),
        open(Some("sel=a"), None, Some("map.html"), false)
    );
    assert_eq!(parsed(&["open", "-h"]), Parsed::Help(Topic::Open));
    assert_eq!(
        usage(&["open", "a=1", "b=2"]).0,
        "\"ikarita open\" takes one position and got 'b=2'. Put a position in single quotes. Run \"ikarita open --help\"."
    );
    assert_eq!(
        usage(&["open", "--since"]).0,
        "the option --since needs a value. For example: ikarita open --since HEAD~1."
    );
}

#[test]
fn the_options_of_share_and_unshare() {
    let share = |position: Option<&str>, days: Option<&str>, service: Option<&str>, list| {
        Parsed::Run(Command::Share {
            position: position.map(str::to_owned),
            days: days.map(str::to_owned),
            service: service.map(str::to_owned),
            since: None,
            list,
            json: false,
        })
    };
    assert_eq!(parsed(&["share"]), share(None, None, None, false));
    assert_eq!(
        parsed(&[
            "share",
            "--days",
            "7",
            "view=change",
            "--service=http://localhost:1"
        ]),
        share(
            Some("view=change"),
            Some("7"),
            Some("http://localhost:1"),
            false
        )
    );
    // The command checks the value of --days, not the parse.
    assert_eq!(
        parsed(&["share", "--days=0"]),
        share(None, Some("0"), None, false)
    );
    assert_eq!(parsed(&["share", "--list"]), share(None, None, None, true));
    assert_eq!(parsed(&["help", "share"]), Parsed::Help(Topic::Share));
    assert_eq!(parsed(&["unshare", "-h"]), Parsed::Help(Topic::Unshare));
    // An identifier can start with `-`.
    assert_eq!(
        parsed(&["unshare", "-q2-7wAAAAC-ASNFZ4mrzQ", "--json"]),
        Parsed::Run(Command::Unshare {
            target: "-q2-7wAAAAC-ASNFZ4mrzQ".to_owned(),
            json: true
        })
    );
    let cases: &[(&[&str], &str)] = &[
        (
            &["share", "--days"],
            "the option --days needs a value. For example: ikarita share --days 7.",
        ),
        (
            &["share", "--service"],
            "the option --service needs a value. For example: ikarita share --service https://ikarita.dev.",
        ),
        (
            &["share", "--list", "--days", "7"],
            "--list cannot go with --days. Run \"ikarita share --help\".",
        ),
        (
            &["share", "--list", "view=change"],
            "--list cannot go with a position. Run \"ikarita share --help\".",
        ),
        (
            &["share", "view=change", "view=impact"],
            "\"ikarita share\" takes one position and got 'view=impact'. Put a position in single quotes. Run \"ikarita share --help\".",
        ),
        (
            &["unshare"],
            "\"ikarita unshare\" needs a link or an identifier. For example: ikarita unshare 3q2-7wAAAAC-ASNFZ4mrzQ.",
        ),
        (
            &["unshare", "a", "b"],
            "\"ikarita unshare\" takes one link or identifier and got 'b'. Put a link in single quotes. Run \"ikarita unshare --help\".",
        ),
        (
            &["unshare", "--days", "7"],
            "unknown option '--days' for \"ikarita unshare\". Run \"ikarita unshare --help\".",
        ),
    ];
    for (args, message) in cases {
        assert_eq!(usage(args).0, *message, "{args:?}");
    }
}
