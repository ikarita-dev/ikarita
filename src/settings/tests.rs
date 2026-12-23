use super::{Settings, Template, custom_rule, edited};

#[test]
fn no_table_and_no_key_give_no_template() {
    assert_eq!(Settings::parse("").expect("read").0, Settings::default());
    let (settings, notes) = Settings::parse("[descriptions]\n").expect("read");
    assert_eq!((settings, notes.len()), (Settings::default(), 0));
}

#[test]
fn the_three_templates_are_read() {
    for (name, template) in [("doc", Template::Doc), ("plain", Template::Plain)] {
        let text = format!("# Settings.\n[descriptions]\ntemplate = \"{name}\"\n");
        let (settings, _) = Settings::parse(&text).expect("read");
        assert_eq!(settings.template, Some(template));
        assert_eq!(settings.custom, None);
    }
    let text = "[descriptions]\ntemplate = \"custom\"\ncustom = '''\n/**\n * Summary: {description}\n */\n'''\n";
    let (settings, _) = Settings::parse(text).expect("read");
    assert_eq!(settings.template, Some(Template::Custom));
    assert_eq!(
        settings.custom.as_deref(),
        Some("/**\n * Summary: {description}\n */")
    );
    assert!(settings.reader_custom().is_some());
}

#[test]
fn a_bad_value_is_settings_bad_with_its_line() {
    let error =
        Settings::parse("# One.\n\n[descriptions]\ntemplate = \"jsdoc\"\n").expect_err("bad");
    assert_eq!(error.code, "settings-bad");
    assert!(
        error.message.starts_with(
            "ikarita.toml:4: template must be doc, plain, custom or file, not 'jsdoc'"
        ),
        "{}",
        error.message
    );
    let error = Settings::parse("[descriptions]\ntemplate = 3\n").expect_err("bad");
    assert!(
        error
            .message
            .starts_with("ikarita.toml:2: template must be a text"),
        "{}",
        error.message
    );
    let error = Settings::parse("[descriptions\n").expect_err("bad");
    assert!(
        error
            .message
            .starts_with("ikarita.toml:1: the file is not TOML"),
        "{}",
        error.message
    );
    let error = Settings::parse("[descriptions]\ntemplate = \"custom\"\n").expect_err("bad");
    assert!(
        error.message.contains("needs the key custom"),
        "{}",
        error.message
    );
    let error = Settings::parse("[descriptions]\ntemplate = \"custom\"\ncustom = \"// x\"\n")
        .expect_err("bad");
    assert!(
        error
            .message
            .starts_with("ikarita.toml:3: custom: Write {description} exactly one time."),
        "{}",
        error.message
    );
}

#[test]
fn an_unknown_key_is_a_note_and_stays() {
    let text = "[descriptions]\ntemplate = \"doc\"\nwidth = 80\n\n[colours]\nink = true\n";
    let (settings, notes) = Settings::parse(text).expect("read");
    assert_eq!(settings.template, Some(Template::Doc));
    let notes: Vec<_> = notes
        .iter()
        .map(|note| (note.code, note.message.clone()))
        .collect();
    assert_eq!(notes.len(), 2);
    assert!(
        notes
            .iter()
            .all(|(code, _)| *code == "settings-key-unknown")
    );
    assert!(notes[0].1.starts_with("ikarita.toml:5: "), "{}", notes[0].1);
    assert!(
        notes[1].1.contains("'descriptions.width'"),
        "{}",
        notes[1].1
    );
    let new = edited(Some(text), Template::Plain, None).expect("edit");
    assert_eq!(
        new,
        "[descriptions]\ntemplate = \"plain\"\nwidth = 80\n\n[colours]\nink = true\n"
    );
}

#[test]
fn the_write_keeps_each_other_line() {
    assert_eq!(
        edited(None, Template::Doc, None).expect("edit"),
        "# Settings of ikarita for this repository.\n[descriptions]\ntemplate = \"doc\"\n"
    );
    let old = "# Ours.\n[tools] # the tools\nname = \"x\"  # kept\n\n[descriptions]\n# The form.\ntemplate = \"doc\" # first\n";
    let new = edited(
        Some(old),
        Template::Custom,
        Some("// Team: web\n// {description}"),
    )
    .expect("edit");
    assert_eq!(
        new,
        "# Ours.\n[tools] # the tools\nname = \"x\"  # kept\n\n[descriptions]\n# The form.\ntemplate = \"custom\" # first\ncustom = '''\n// Team: web\n// {description}\n'''\n"
    );
    let (settings, _) = Settings::parse(&new).expect("read");
    assert_eq!(
        settings.custom.as_deref(),
        Some("// Team: web\n// {description}")
    );
    let back = edited(Some(&new), Template::Doc, None).expect("edit");
    assert_eq!(
        back,
        "# Ours.\n[tools] # the tools\nname = \"x\"  # kept\n\n[descriptions]\n# The form.\ntemplate = \"doc\" # first\n"
    );
    assert!(edited(Some("descriptions = 1\n"), Template::Doc, None).is_err());
}

#[test]
fn the_custom_rules_name_the_first_rule_that_fails() {
    assert_eq!(custom_rule("/** @file {description} */"), Ok(()));
    assert_eq!(custom_rule("// Team: web\n// {description}"), Ok(()));
    assert_eq!(
        custom_rule("/* {description} */ {description}"),
        Err("Write {description} exactly one time.")
    );
    assert_eq!(
        custom_rule("// {description}\nconst a = 1;"),
        Err("Write a comment: start with /* and end with */, or start each line with //.")
    );
    assert_eq!(
        custom_rule("/* a */ /* {description} */"),
        Err("Write a comment: start with /* and end with */, or start each line with //.")
    );
    let long = format!("/*\n{}{{description}}\n*/", " * x\n".repeat(11));
    assert_eq!(
        custom_rule(&long),
        Err("Use at most 12 lines and 600 bytes.")
    );
    let wide = format!("// {{description}} {}", "x".repeat(600));
    assert_eq!(
        custom_rule(&wide),
        Err("Use at most 12 lines and 600 bytes.")
    );
    assert_eq!(
        custom_rule("/**\n * @author A\n * {description}\n */"),
        Err("Put {description} before each line that starts with @.")
    );
}

#[test]
fn the_write_renames_a_temporary_file_over_the_old_file() {
    let folder = std::env::temp_dir().join(format!("ikarita-settings-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    let path = folder.join("ikarita.toml");
    let _ = std::fs::remove_file(&path);
    assert!(super::write(&folder, Template::Doc, None).expect("write"));
    assert!(!super::write(&folder, Template::Doc, None).expect("write"));
    assert!(super::write(&folder, Template::Plain, None).expect("write"));
    assert_eq!(
        std::fs::read_to_string(&path).expect("read"),
        "# Settings of ikarita for this repository.\n[descriptions]\ntemplate = \"plain\"\n"
    );
    let left: Vec<_> = std::fs::read_dir(&folder)
        .expect("list")
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert_eq!(left.len(), 1, "{left:?}");
    std::fs::remove_dir_all(&folder).expect("clean");
}
