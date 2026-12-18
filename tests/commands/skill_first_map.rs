//! The skill at `map` (15, "The skill at `map`"; 10e, "The tests of the
//! skill", 9; D327): the first map installs the skill where the folder of
//! an agent tool is there, a later map updates an older skill of the
//! tool, and `--no-skill`, the variable, CI, `check` and `open` write none.

use std::ffi::OsString;
use std::fs;

use serde_json::Value;

use super::harness::{TestRepo, with_spec_version};
use super::skill::{agents, claude, home, place, skill_text, text_of_version};

#[test]
fn the_first_map_installs_the_skill_and_says_where() {
    let repo = TestRepo::with_example("example-shop");
    fs::create_dir(home(&repo).join(".agents")).expect("the folder");
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let line = format!(
        "ikarita: installed the skill {}. Set IKARITA_NO_SKILL=1 to stop this.\n",
        place(&agents(&repo))
    );
    assert!(ran.stderr.contains(&line), "{}", ran.stderr);
    assert_eq!(
        fs::read_to_string(agents(&repo)).expect("the file"),
        skill_text()
    );
    // No folder `~/.claude`: no skill there, and no folder made.
    assert!(!home(&repo).join(".claude").exists());
}

/// D334: one line names both places, and what each is for.
#[test]
fn with_both_folders_one_line_names_both_places() {
    let repo = TestRepo::with_example("example-shop");
    fs::create_dir(home(&repo).join(".claude")).expect("the folder");
    fs::create_dir(home(&repo).join(".agents")).expect("the folder");
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let line = format!(
        "ikarita: installed the skill {} and {}. Set IKARITA_NO_SKILL=1 to stop this.\n",
        place(&claude(&repo)),
        place(&agents(&repo))
    );
    assert!(ran.stderr.contains(&line), "{}", ran.stderr);
    assert_eq!(ran.stderr.matches("the skill").count(), 1, "{}", ran.stderr);
}

#[test]
fn no_folder_of_an_agent_tool_no_skill_option_and_the_variable_write_none() {
    let repo = TestRepo::with_example("example-shop");
    let ran = repo.run(&["map", "--json"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(!home(&repo).join(".agents").exists());
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let setup = document["map"]["setup"].as_array().expect("a list");
    assert!(
        setup
            .iter()
            .all(|item| !item["action"].as_str().unwrap_or("").starts_with("skill"))
    );
    for (args, env) in [
        (vec!["map", "--no-skill"], vec![]),
        (vec!["map"], vec![("IKARITA_NO_SKILL", OsString::from("1"))]),
        (vec!["map"], vec![("CI", OsString::from("true"))]),
    ] {
        let repo = TestRepo::with_example("example-shop");
        fs::create_dir(home(&repo).join(".claude")).expect("the folder");
        let env: Vec<(&str, &OsString)> = env.iter().map(|(k, v)| (*k, v)).collect();
        let ran = repo.run_with(&args, &env);
        assert_eq!(ran.code, Some(0), "{}", ran.stderr);
        assert!(!claude(&repo).exists(), "{args:?}");
        assert!(!ran.stderr.contains("skill"), "{}", ran.stderr);
    }
}

#[test]
fn a_later_map_updates_an_older_skill_and_check_and_open_write_none() {
    let repo = TestRepo::with_example("example-shop");
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    fs::create_dir_all(agents(&repo).parent().expect("a folder")).expect("the folder");
    fs::write(agents(&repo), text_of_version("0.0.9")).expect("the file");
    for args in [&["check"][..], &["open", "--out", "../tmp/page.html"][..]] {
        repo.run(args);
        assert_eq!(
            fs::read_to_string(agents(&repo)).expect("the file"),
            text_of_version("0.0.9")
        );
    }
    let ran = repo.run(&["map", "--json"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(
        with_spec_version(&ran.stderr).contains(&format!(
            "ikarita: updated the skill {} from ikarita 0.0.9 to 0.1.0.",
            place(&agents(&repo))
        )),
        "{}",
        ran.stderr
    );
    assert!(
        !ran.stderr.contains("skill-outdated") && !ran.stderr.contains("Run \"ikarita skill\"")
    );
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let setup = document["map"]["setup"].as_array().expect("a list");
    assert!(setup.iter().any(|item| item["action"] == "skill-updated"
        && item["path"] == agents(&repo).display().to_string()));
    assert_eq!(
        fs::read_to_string(agents(&repo)).expect("the file"),
        skill_text()
    );
    // A newer skill stays, with the note of a different version.
    fs::write(agents(&repo), text_of_version("99.0.0")).expect("the file");
    let ran = repo.run(&["map"]);
    assert!(
        ran.stderr.contains("Run \"ikarita skill\" to update it."),
        "{}",
        ran.stderr
    );
    assert_eq!(
        fs::read_to_string(agents(&repo)).expect("the file"),
        text_of_version("99.0.0")
    );
}
