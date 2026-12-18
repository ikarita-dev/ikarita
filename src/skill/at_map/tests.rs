//! The skill at `map` (15, D327) in a home folder of the test: the first
//! map installs it only where the folder of an agent tool is there, a
//! later map updates only an older skill of the tool, and CI, the variable
//! and a foreign file stop it.

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{Done, off_variable, skill_at_map};
use crate::skill::text;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// A new home folder; it is removed at the end of the test.
struct Home(PathBuf);

impl Home {
    fn new(tools: &[&str]) -> Home {
        let number = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path =
            std::env::temp_dir().join(format!("skill-at-map-test-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a folder");
        for tool in tools {
            fs::create_dir_all(path.join(tool)).expect("a folder");
        }
        Home(path)
    }

    fn env(&self, more: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
        let mut env = vec![("HOME".into(), self.0.clone().into_os_string())];
        env.extend(more.iter().map(|(k, v)| ((*k).into(), (*v).into())));
        env
    }

    fn skill(&self, tool: &str) -> PathBuf {
        self.0.join(tool).join("skills/ikarita/SKILL.md")
    }

    fn write(&self, tool: &str, text: &str) {
        let path = self.skill(tool);
        fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        fs::write(path, text).expect("a file");
    }

    fn read(&self, tool: &str) -> String {
        fs::read_to_string(self.skill(tool)).expect("a file")
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_first_map_installs_where_an_agent_tool_is_there() {
    let home = Home::new(&[".claude", ".agents"]);
    let done = skill_at_map(&home.env(&[]), &home.0, "0.2.0", true);
    assert_eq!(
        done,
        [
            Done::Installed(home.skill(".claude")),
            Done::Installed(home.skill(".agents")),
        ]
    );
    assert_eq!(home.read(".claude"), text("0.2.0"));
    // A later map with the same version writes nothing.
    assert!(skill_at_map(&home.env(&[]), &home.0, "0.2.0", false).is_empty());
}

#[test]
fn no_folder_of_an_agent_tool_gives_no_write_and_no_folder() {
    let home = Home::new(&[]);
    assert!(skill_at_map(&home.env(&[]), &home.0, "0.2.0", true).is_empty());
    assert!(!home.0.join(".agents").exists());
    assert!(!home.0.join(".claude").exists());
}

#[test]
fn ci_and_the_variable_turn_it_off() {
    let home = Home::new(&[".agents"]);
    let off = off_variable();
    for more in [
        [("CI", "true")],
        [("GITHUB_ACTIONS", "true")],
        [(off.as_str(), "1")],
    ] {
        assert!(skill_at_map(&home.env(&more), &home.0, "0.2.0", true).is_empty());
    }
    assert!(!home.skill(".agents").exists());
    // An empty variable does not turn it off.
    let empty = [(off.as_str(), "")];
    assert_eq!(
        skill_at_map(&home.env(&empty), &home.0, "0.2.0", true).len(),
        1
    );
}

#[test]
fn a_later_map_updates_only_an_older_skill_and_never_a_foreign_one() {
    let home = Home::new(&[".claude", ".agents"]);
    let foreign = "---\nname: other\n---\n\nA skill of the person.\n";
    home.write(".claude", &text("0.1.0-alpha.7"));
    home.write(".agents", foreign);
    let done = skill_at_map(&home.env(&[]), &home.0, "0.1.0-alpha.8", false);
    assert_eq!(
        done,
        [Done::Updated {
            path: home.skill(".claude"),
            before: "0.1.0-alpha.7".to_owned()
        }]
    );
    assert_eq!(home.read(".agents"), foreign);
    // A newer skill stays; a later map installs no missing skill.
    home.write(".claude", &text("0.1.0-alpha.10"));
    assert!(skill_at_map(&home.env(&[]), &home.0, "0.1.0-alpha.9", false).is_empty());
    fs::remove_file(home.skill(".claude")).expect("removed");
    assert!(skill_at_map(&home.env(&[]), &home.0, "0.1.0-alpha.9", false).is_empty());
}
