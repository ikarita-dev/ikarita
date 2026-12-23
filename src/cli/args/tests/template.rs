//! The arguments of `template` (23a, D358).

use super::super::{Command, Parsed, Topic};
use super::{parsed, usage};

#[test]
fn the_options_of_template() {
    let template = |name: Option<&str>, text: Option<&str>, json| {
        Parsed::Run(Command::Template {
            name: name.map(str::to_owned),
            text: text.map(str::to_owned),
            json,
        })
    };
    assert_eq!(parsed(&["template"]), template(None, None, false));
    assert_eq!(
        parsed(&["template", "doc", "--json"]),
        template(Some("doc"), None, true)
    );
    assert_eq!(
        parsed(&["template", "plain"]),
        template(Some("plain"), None, false)
    );
    assert_eq!(
        parsed(&["template", "custom", "--text", "// {description}"]),
        template(Some("custom"), Some("// {description}"), false)
    );
    assert_eq!(
        parsed(&["template", "custom", "--text=/** {description} */"]),
        template(Some("custom"), Some("/** {description} */"), false)
    );
    assert_eq!(parsed(&["help", "template"]), Parsed::Help(Topic::Template));
    assert_eq!(
        parsed(&["template", "x", "-h"]),
        Parsed::Help(Topic::Template)
    );
}

#[test]
fn the_usage_errors_of_template() {
    assert_eq!(
        usage(&["template", "jsdoc"]).0,
        "'jsdoc' is not a description template: use doc, plain, custom or file. Run \"ikarita template --help\"."
    );
    assert!(usage(&["template", "custom"]).0.contains("--text"));
    assert!(
        usage(&["template", "doc", "--text", "x"])
            .0
            .contains("--text")
    );
    assert!(usage(&["template", "doc", "plain"]).0.contains("plain"));
}
