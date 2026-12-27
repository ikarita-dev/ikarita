use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use ikarita_model::NAME;

use super::merge_driver;

/// A folder with the three files of git, and the driver run there.
struct Merge(PathBuf);

impl Merge {
    fn new(name: &str) -> Merge {
        let folder =
            std::env::temp_dir().join(format!("merge-driver-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        Merge(folder)
    }

    /// Runs the driver for the path; gives its code and the result.
    fn run(&self, path: &str, base: &str, current: &str, other: &str) -> (i32, String) {
        for (file, text) in [("o", base), ("a", current), ("b", other)] {
            fs::write(self.0.join(file), text).expect("a file");
        }
        let args: Vec<OsString> = ["o", "a", "b", path].map(OsString::from).to_vec();
        // No setting of the person (`merge.conflictStyle`) reaches git.
        let mut env: Vec<(OsString, OsString)> = std::env::vars_os()
            .filter(|(key, _)| key == "PATH")
            .collect();
        env.push(("HOME".into(), self.0.clone().into_os_string()));
        env.push(("GIT_CONFIG_NOSYSTEM".into(), "1".into()));
        let code = merge_driver(&args, &env, &self.0);
        (code, fs::read_to_string(self.0.join("a")).expect("a file"))
    }
}

impl Drop for Merge {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn page(text: &str) -> String {
    format!("---\ntype: Part\nx-{NAME}-format: \"1\"\n---\n{text}\n")
}

#[test]
fn a_map_page_keeps_the_page_of_the_current_branch() {
    let merge = Merge::new("page");
    let path = format!("docs/{NAME}/crate/demo.md");
    let (code, text) = merge.run(&path, &page("base"), &page("ours"), &page("theirs"));
    assert_eq!((code, text), (0, page("ours")));
    // The attribute file of the folder too.
    let attributes = format!("# x-{NAME}-format: \"1\"\n");
    let (code, text) = merge.run(
        &format!("docs/{NAME}/.gitattributes"),
        "",
        &format!("{attributes}a\n"),
        &format!("{attributes}b\n"),
    );
    assert_eq!((code, text), (0, format!("{attributes}a\n")));
}

#[test]
fn a_foreign_file_gets_the_normal_merge() {
    let merge = Merge::new("foreign");
    let path = format!("docs/{NAME}/notes.txt");
    let base = "line1\nline2\nline3\n";
    let (code, text) = merge.run(
        &path,
        base,
        "line1 OURS\nline2\nline3\n",
        "line1\nline2\nline3 THEIRS\n",
    );
    assert_eq!(
        (code, text.as_str()),
        (0, "line1 OURS\nline2\nline3 THEIRS\n")
    );
    let (code, text) = merge.run(
        &path,
        base,
        "line1\nOURS\nline3\n",
        "line1\nTHEIRS\nline3\n",
    );
    assert_eq!(code, 1);
    assert!(
        text.contains("<<<<<<< current\nOURS\n=======\nTHEIRS\n>>>>>>> other\n"),
        "{text}"
    );
}

#[test]
fn a_page_against_a_foreign_file_gets_the_normal_merge() {
    let merge = Merge::new("mixed");
    let path = format!("docs/{NAME}/notes.md");
    // The other branch wrote its own file at the path: not a map file.
    let (code, text) = merge.run(&path, "", &page("ours"), "# Notes\n");
    assert_eq!(code, 1);
    assert!(text.contains("# Notes"), "{text}");
    // A page under a name that is not a map file name is foreign.
    let (code, _) = merge.run(&format!("docs/{NAME}/page.txt"), "", &page("a"), &page("b"));
    assert_eq!(code, 1);
}

#[test]
fn wrong_arguments_or_a_missing_git_give_a_conflict() {
    let merge = Merge::new("wrong");
    assert_eq!(merge_driver(&[OsString::from("o")], &[], &merge.0), 1);
    for (file, text) in [("o", "x\n"), ("a", "y\n"), ("b", "z\n")] {
        fs::write(merge.0.join(file), text).expect("a file");
    }
    let args: Vec<OsString> = ["o", "a", "b", "notes.txt"].map(OsString::from).to_vec();
    let no_git = [(OsString::from("PATH"), OsString::from("/nonexistent"))];
    assert_eq!(merge_driver(&args, &no_git, &merge.0), 1);
    assert_eq!(
        fs::read_to_string(merge.0.join("a")).expect("a file"),
        "y\n"
    );
}

/// The attributes of a repository can give this driver to another file: a
/// change of the other branch to it is never lost (D1083).
#[test]
fn a_file_outside_of_the_map_folder_gets_the_normal_merge() {
    let merge = Merge::new("outside");
    for path in [
        "NOTES.md".to_owned(),
        format!("docs/{NAME}-notes/a.md"),
        format!("app/docs/{NAME}/a.md"),
    ] {
        let (code, text) = merge.run(&path, &page("a\nb\nc"), &page("A\nb\nc"), &page("a\nb\nC"));
        assert_eq!((code, text), (0, page("A\nb\nC")), "{path}");
    }
}
