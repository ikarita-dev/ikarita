//! The export of a tree (13a), the paths that the tool adds and the
//! replacement of a commit (11a), in temporary repositories.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;

use super::tests::{Folder, env, setup};
use super::{Git, ReplaceError, Source};

/// Git with the temporary folder of the system in `tmp/` of the folder.
pub(super) fn git(folder: &Path) -> Git {
    let mut env = env(folder);
    let tmp = folder.join("tmp");
    fs::create_dir_all(&tmp).expect("a folder");
    env.push(("TMPDIR".into(), tmp.into_os_string()));
    Git::find(&env, folder)
        .expect("git on the PATH")
        .with_name("tool")
}

/// A repository with two files, a symbolic link and a commit.
pub(super) fn repository(folder: &Folder) -> std::path::PathBuf {
    let repo = folder.0.join("repo");
    fs::create_dir_all(repo.join("src")).expect("a folder");
    fs::write(repo.join("a.txt"), "a\n").expect("a file");
    fs::write(repo.join("src/b.rs"), "fn b() {}\n").expect("a file");
    let run = repo.join("run.sh");
    fs::write(&run, "#!/bin/sh\n").expect("a file");
    fs::set_permissions(&run, fs::Permissions::from_mode(0o755)).expect("a mode");
    symlink("a.txt", repo.join("link")).expect("a link");
    setup(&repo, &["init", "-q"]);
    setup(&repo, &["add", "-A"]);
    setup(&repo, &["commit", "-q", "-m", "first"]);
    repo
}

/// The entries of the temporary folder of the system.
fn temporary(folder: &Folder) -> Vec<OsString> {
    fs::read_dir(folder.0.join("tmp"))
        .expect("a folder")
        .flatten()
        .map(|entry| entry.file_name())
        .collect()
}

#[test]
fn exports_the_regular_files_of_a_commit_and_deletes_the_folder() {
    let folder = Folder::new();
    let repo = repository(&folder);
    // A change in the working folder is not in the export of the commit.
    fs::write(repo.join("a.txt"), "changed\n").expect("a file");
    let git = git(&folder.0);
    let export = git
        .export(&repo, Source::Commit("HEAD"), &|_| false)
        .expect("an export");
    assert_eq!(export.files, ["a.txt", "run.sh", "src/b.rs"]);
    assert_eq!(
        fs::read_to_string(export.tree.join("a.txt")).expect("a file"),
        "a\n"
    );
    assert!(fs::symlink_metadata(export.tree.join("link")).is_err());
    let mode = fs::metadata(export.folder())
        .expect("a folder")
        .permissions();
    assert_eq!(mode.mode() & 0o777, 0o700);
    let name = export
        .folder()
        .file_name()
        .expect("a name")
        .to_string_lossy();
    assert!(
        name.starts_with("tool-") && name.len() == "tool-".len() + 16,
        "{name}"
    );
    assert!(export.folder().starts_with(folder.0.join("tmp")));
    // The index of the worktree did not change.
    assert_eq!(
        setup_output(&repo, &["status", "--porcelain"]),
        " M a.txt\n"
    );
    drop(export);
    assert!(temporary(&folder).is_empty());
}

#[test]
fn exports_an_index_with_no_read_tree() {
    let folder = Folder::new();
    let repo = repository(&folder);
    fs::write(repo.join("new.txt"), "staged\n").expect("a file");
    setup(&repo, &["add", "new.txt"]);
    fs::write(repo.join("new.txt"), "not staged\n").expect("a file");
    let index = repo.join(".git/index");
    let export = git(&folder.0)
        .export(&repo, Source::Index(&index), &|_| false)
        .expect("an export");
    assert_eq!(export.index, index);
    assert_eq!(export.files, ["a.txt", "new.txt", "run.sh", "src/b.rs"]);
    assert_eq!(
        fs::read_to_string(export.tree.join("new.txt")).expect("a file"),
        "staged\n"
    );
}

#[test]
fn turns_off_each_filter_of_the_configuration() {
    let folder = Folder::new();
    let repo = repository(&folder);
    fs::write(repo.join(".gitattributes"), "*.txt filter=loud\n").expect("a file");
    setup(&repo, &["add", ".gitattributes"]);
    setup(&repo, &["commit", "-q", "-m", "attributes"]);
    // A smudge filter that would change the bytes, and that is required.
    setup(&repo, &["config", "filter.loud.smudge", "tr a-z A-Z"]);
    let export = git(&folder.0)
        .export(&repo, Source::Commit("HEAD"), &|_| false)
        .expect("an export");
    assert_eq!(
        fs::read_to_string(export.tree.join("a.txt")).expect("a file"),
        "a\n"
    );
    drop(export);
    // A required filter that is not `lfs` has no command: the export
    // fails, and its folder is deleted.
    setup(&repo, &["config", "filter.loud.required", "true"]);
    assert!(
        git(&folder.0)
            .export(&repo, Source::Commit("HEAD"), &|_| false)
            .is_err()
    );
    assert!(temporary(&folder).is_empty());
}

#[test]
fn a_temporary_folder_inside_the_worktree_goes_to_tmp() {
    let folder = Folder::new();
    let repo = repository(&folder);
    let env = vec![
        ("PATH".into(), std::env::var_os("PATH").unwrap_or_default()),
        ("HOME".into(), folder.0.clone().into_os_string()),
        ("TMPDIR".into(), repo.join("src").into_os_string()),
    ];
    let git = Git::find(&env, &folder.0).expect("git");
    let temp = git.temp_folder(&repo).expect("a folder");
    assert!(temp.path().starts_with("/tmp"), "{}", temp.path().display());
}

#[test]
fn adds_and_removes_only_the_paths_that_it_names() {
    let folder = Folder::new();
    let repo = repository(&folder);
    fs::create_dir_all(repo.join("docs/map")).expect("a folder");
    fs::write(repo.join("docs/map/old.md"), "old\n").expect("a file");
    fs::write(repo.join("docs/map/*.md"), "star\n").expect("a file");
    setup(&repo, &["add", "-A"]);
    setup(&repo, &["commit", "-q", "-m", "pages"]);
    fs::remove_file(repo.join("docs/map/old.md")).expect("a delete");
    fs::write(repo.join("docs/map/new.md"), "new\n").expect("a file");
    fs::write(repo.join("docs/map/foreign.md"), "foreign\n").expect("a file");
    fs::write(repo.join("docs/map/*.md"), "star changed\n").expect("a file");
    let git = git(&folder.0);
    git.add_paths(
        &repo,
        None,
        &["docs/map/new.md".to_owned()],
        &["docs/map/old.md".to_owned(), "docs/map/gone.md".to_owned()],
    )
    .expect("an add");
    // `*.md` is a literal path: it is not added by the pattern.
    assert_eq!(
        setup_output(&repo, &["status", "--porcelain"]),
        " M docs/map/*.md\nA  docs/map/new.md\nD  docs/map/old.md\n?? docs/map/foreign.md\n"
    );
    assert_eq!(
        git.index_paths(&repo, None, "docs/map").expect("paths"),
        ["docs/map/*.md", "docs/map/new.md"]
    );
    assert!(temporary(&folder).is_empty());
}

/// Each edit is found, also one with the same size in the same second.
#[test]
fn names_each_path_that_git_add_would_change() {
    let folder = Folder::new();
    let repo = repository(&folder);
    fs::create_dir_all(repo.join("docs/map/x")).expect("a folder");
    for name in ["a", "b", "x/c", "gone"] {
        fs::write(repo.join("docs/map").join(name), "old\n").expect("a file");
    }
    setup(&repo, &["add", "-A"]);
    let git = git(&folder.0);
    let changed = |index| git.unstaged_paths(&repo, index, "docs/map").expect("paths");
    assert_eq!(changed(None), Vec::<String>::new());
    fs::write(repo.join("docs/map/b"), "new\n").expect("a file");
    fs::write(repo.join("docs/map/x/c"), "longer\n").expect("a file");
    fs::write(repo.join("docs/map/new"), "new\n").expect("a file");
    fs::write(repo.join("a.txt"), "outside of the folder\n").expect("a file");
    fs::remove_file(repo.join("docs/map/gone")).expect("a delete");
    let all = ["docs/map/b", "docs/map/gone", "docs/map/x/c"];
    assert_eq!(changed(None), all);
    // The index that the call names.
    let other = folder.0.join("other-index");
    fs::copy(repo.join(".git/index"), &other).expect("a copy");
    setup(&repo, &["add", "docs/map/b"]);
    assert_eq!(changed(None), all[1..]);
    assert_eq!(changed(Some(&other)), all);
}

#[test]
fn replaces_head_with_a_tree_and_keeps_the_message_and_the_author() {
    let folder = Folder::new();
    let repo = repository(&folder);
    fs::write(repo.join("a.txt"), "second\n").expect("a file");
    setup(&repo, &["add", "a.txt"]);
    setup(&repo, &["commit", "-q", "-m", "second\n\nwith a body  \n"]);
    let git = git(&folder.0);
    let before = setup_output(&repo, &["cat-file", "commit", "HEAD"]);
    let parent = setup_output(&repo, &["rev-parse", "HEAD^"]);
    // The same tree: nothing to replace.
    let tree = git
        .revision(&repo, "HEAD^{tree}")
        .expect("a call")
        .expect("a tree");
    assert_eq!(git.replace_head(&repo, &tree, "test").expect("a run"), None);
    fs::write(repo.join("map.md"), "map\n").expect("a file");
    setup(&repo, &["add", "map.md"]);
    let tree = git.write_tree(&repo, None).expect("a tree");
    let replaced = git
        .replace_head(&repo, &tree, "test: replace")
        .expect("a run")
        .expect("a replacement");
    assert_eq!(
        setup_output(&repo, &["rev-parse", "HEAD"]).trim(),
        replaced.new
    );
    assert_eq!(setup_output(&repo, &["rev-parse", "HEAD^"]), parent);
    let after = setup_output(&repo, &["cat-file", "commit", "HEAD"]);
    let message = |text: &str| text.split_once("\n\n").expect("a message").1.to_owned();
    assert_eq!(message(&after), message(&before));
    let author = |text: &str| {
        text.lines()
            .find(|line| line.starts_with("author "))
            .expect("an author")
            .to_owned()
    };
    assert_eq!(author(&after), author(&before));
    assert_eq!(
        setup_output(&repo, &["reflog", "-1", "--format=%gs"]),
        format!(
            "test: replace {}; to undo the commit, reset to {}\n",
            &replaced.old[..12],
            &parent[..12]
        )
    );
    assert_eq!(setup_output(&repo, &["status", "--porcelain"]), "");
}

#[test]
fn does_not_replace_a_commit_with_an_encoding_header() {
    let folder = Folder::new();
    let repo = repository(&folder);
    setup(&repo, &["config", "i18n.commitEncoding", "ISO-8859-1"]);
    setup(&repo, &["commit", "-q", "--allow-empty", "-m", "encoded"]);
    fs::write(repo.join("map.md"), "map\n").expect("a file");
    setup(&repo, &["add", "map.md"]);
    let git = git(&folder.0);
    let tree = git.write_tree(&repo, None).expect("a tree");
    let head = setup_output(&repo, &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    assert_eq!(
        git.replace_head(&repo, &tree, "test"),
        Err(ReplaceError::Header {
            old: head,
            name: "encoding".to_owned()
        })
    );
}

#[test]
fn does_not_replace_a_commit_with_a_header_that_commit_tree_drops() {
    let folder = Folder::new();
    let repo = repository(&folder);
    let raw = setup_output(&repo, &["cat-file", "commit", "HEAD"]);
    let (headers, message) = raw.split_once("\n\n").expect("a message");
    // A `mergetag` header, with its lines that go on with a space.
    let object = format!(
        "{headers}\nmergetag object 0000000000000000000000000000000000000000\n type commit\n tag v1\n\n{message}"
    );
    let file = folder.0.join("object");
    fs::write(&file, object).expect("a file");
    let commit = setup_output(
        &repo,
        &["hash-object", "-t", "commit", "-w", &file.to_string_lossy()],
    )
    .trim()
    .to_owned();
    setup(&repo, &["update-ref", "HEAD", &commit]);
    fs::write(repo.join("map.md"), "map\n").expect("a file");
    setup(&repo, &["add", "map.md"]);
    let git = git(&folder.0);
    let tree = git.write_tree(&repo, None).expect("a tree");
    assert_eq!(
        git.replace_head(&repo, &tree, "test"),
        Err(ReplaceError::Header {
            old: commit.clone(),
            name: "mergetag".to_owned()
        })
    );
    assert_eq!(setup_output(&repo, &["rev-parse", "HEAD"]).trim(), commit);
}

#[test]
fn a_temporary_folder_through_a_link_into_the_worktree_goes_to_tmp() {
    let folder = Folder::new();
    let repo = repository(&folder);
    let link = folder.0.join("tmp-link");
    symlink(repo.join("src"), &link).expect("a link");
    let env = vec![
        ("PATH".into(), std::env::var_os("PATH").unwrap_or_default()),
        ("HOME".into(), folder.0.clone().into_os_string()),
        ("TMPDIR".into(), link.into_os_string()),
    ];
    let git = Git::find(&env, &folder.0).expect("git");
    let temp = git.temp_folder(&repo).expect("a folder");
    assert!(temp.path().starts_with("/tmp"), "{}", temp.path().display());
    let env = vec![
        ("PATH".into(), std::env::var_os("PATH").unwrap_or_default()),
        ("TMPDIR".into(), OsString::from("relative/tmp")),
    ];
    let git = Git::find(&env, &folder.0).expect("git");
    let temp = git.temp_folder(&repo).expect("a folder");
    assert!(temp.path().starts_with("/tmp"), "{}", temp.path().display());
}

#[test]
fn repairs_the_index_when_the_working_folder_is_head() {
    let folder = Folder::new();
    let repo = repository(&folder);
    fs::write(repo.join("src/b.rs"), "fn c() {}\n").expect("a file");
    setup(&repo, &["add", "src/b.rs"]);
    fs::write(repo.join("src/b.rs"), "fn b() {}\n").expect("a file");
    let git = git(&folder.0);
    assert!(git.repair_index(&repo, "src", "src/notes/").expect("a run"));
    assert_eq!(setup_output(&repo, &["status", "--porcelain"]), "");
    assert!(!git.repair_index(&repo, "src", "src/notes/").expect("a run"));
}

/// The standard output of git in the repository.
fn setup_output(repo: &Path, args: &[&str]) -> String {
    super::tests::setup_output(repo, args)
}
