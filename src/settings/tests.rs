//! The settings file (D346, D590, D594).

use super::Settings;

fn parse(text: &str) -> (bool, Vec<(&'static str, String)>) {
    let (settings, notes) = Settings::parse(text).expect("good settings");
    let notes = notes.into_iter().map(|note| (note.code, note.message));
    (settings.required, notes.collect())
}

#[test]
fn required_is_false_until_the_file_says_true() {
    for text in ["", "[descriptions]\n", "[descriptions]\nrequired = false\n"] {
        assert_eq!(parse(text), (false, Vec::new()));
    }
    assert_eq!(
        parse("[descriptions]\nrequired = true\n"),
        (true, Vec::new())
    );
}

#[test]
fn the_keys_of_the_old_choice_do_nothing_and_give_one_note() {
    let text = "[descriptions]\ntemplate = \"doc\"\ncustom = 3\nrequired = true\n";
    let (required, notes) = parse(text);
    assert!(required);
    assert_eq!(
        notes,
        [(
            "settings-key-old",
            "ikarita.toml:2: the key 'template' does nothing now: each description goes into docs/ikarita/descriptions/. Remove the key.".to_owned()
        )]
    );
    assert_eq!(parse("[descriptions]\ntemplate = \"jsdoc\"\n").1.len(), 1);
}

#[test]
fn an_unknown_key_is_a_note_and_a_bad_value_an_error() {
    let (_, notes) = parse("later = 1\n[descriptions]\nwidth = 80\n");
    assert_eq!(notes.len(), 2);
    assert!(
        notes
            .iter()
            .all(|(code, _)| *code == "settings-key-unknown")
    );
    assert!(notes[1].1.contains("ikarita.toml:3"), "{notes:?}");
    for (text, start) in [
        (
            "[descriptions]\nrequired = 1\n",
            "ikarita.toml:2: required must be true or false.",
        ),
        (
            "descriptions = 1\n",
            "ikarita.toml:1: descriptions must be a table.",
        ),
        ("[descriptions\n", "ikarita.toml:1: the file is not TOML."),
    ] {
        let error = Settings::parse(text).expect_err(text);
        assert_eq!(error.code, "settings-bad");
        assert!(error.message.starts_with(start), "{}", error.message);
    }
}
