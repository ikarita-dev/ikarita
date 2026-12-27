//! The unit tests of the setup (11b, 11c): the hook script, the CI job
//! file and the versions of Go.

use std::path::Path;

use super::script::{is_script, script, shared_script};

/// The exact text of 11b for `pre-commit`: the kept hook first.
const SPEC: &str = r#"#!/bin/sh
# Written by ikarita (hook script 6). Do not edit: ikarita writes this file again.
running="$(pwd -P):pre-commit"
[ "$IKARITA_HOOK_RUNNING" = "$running" ] && exit 0
IKARITA_HOOK_RUNNING="$running"
export IKARITA_HOOK_RUNNING
here="${0%/*}"
[ "$here" = "$0" ] && here=.
kept="$here/before-ikarita/pre-commit"
if [ -f "$kept" ] && [ -x "$kept" ]; then
  "$kept" "$@" || exit $?
fi
(
set -f; cd -P .; top=$PWD; main=; case "${GIT_DIR:-}" in /*/.git/worktrees/*) main="${GIT_DIR%%/.git/worktrees/*}";; esac; folders=; IFS=:; for folder in $PATH; do case "$folder" in /*) if cd -P "$folder" 2>/dev/null; then until [ . -ef "$top" ] || [ . -ef "$main" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef "$top" ] || [ . -ef "$main" ] || [ ! . -ef .. ]; then :; else folders="${folders:+$folders:}$folder"; fi; fi;; esac; done; unset IFS; cd -P "$top"; PATH="${folders:-/}"
if command -v ikarita >/dev/null 2>&1 && ikarita help hook >/dev/null 2>&1; then
  ikarita hook pre-commit "$@" </dev/null || true
elif [ -x '/home/dev/.cargo/bin/ikarita' ]; then
  '/home/dev/.cargo/bin/ikarita' hook pre-commit "$@" </dev/null || true
elif command -v ikarita >/dev/null 2>&1; then
  ikarita hook pre-commit "$@" </dev/null || true
else
  echo 'ikarita: the map was not updated: the command "ikarita" was not found in your PATH (a folder of this repository does not count). Install it, then run "ikarita map" and commit.' >&2
fi
)
exit 0
"#;

/// The exact text of 11b for `post-commit`: ikarita first.
const SPEC_POST: &str = r#"#!/bin/sh
# Written by ikarita (hook script 6). Do not edit: ikarita writes this file again.
running="$(pwd -P):post-commit"
[ "$IKARITA_HOOK_RUNNING" = "$running" ] && exit 0
IKARITA_HOOK_RUNNING="$running"
export IKARITA_HOOK_RUNNING
here="${0%/*}"
[ "$here" = "$0" ] && here=.
kept="$here/before-ikarita/post-commit"
(
set -f; cd -P .; top=$PWD; main=; case "${GIT_DIR:-}" in /*/.git/worktrees/*) main="${GIT_DIR%%/.git/worktrees/*}";; esac; folders=; IFS=:; for folder in $PATH; do case "$folder" in /*) if cd -P "$folder" 2>/dev/null; then until [ . -ef "$top" ] || [ . -ef "$main" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef "$top" ] || [ . -ef "$main" ] || [ ! . -ef .. ]; then :; else folders="${folders:+$folders:}$folder"; fi; fi;; esac; done; unset IFS; cd -P "$top"; PATH="${folders:-/}"
if command -v ikarita >/dev/null 2>&1 && ikarita help hook >/dev/null 2>&1; then
  ikarita hook post-commit "$@" </dev/null || true
elif [ -x '/home/dev/.cargo/bin/ikarita' ]; then
  '/home/dev/.cargo/bin/ikarita' hook post-commit "$@" </dev/null || true
fi
)
if [ -f "$kept" ] && [ -x "$kept" ]; then
  "$kept" "$@" || exit $?
fi
exit 0
"#;

#[test]
fn the_script_of_the_spec() {
    let program = Path::new("/home/dev/.cargo/bin/ikarita");
    let text = script("pre-commit", program);
    assert_eq!(String::from_utf8_lossy(&text), SPEC);
    assert_eq!(
        String::from_utf8_lossy(&script("post-commit", program)),
        SPEC_POST
    );
    assert_eq!(
        String::from_utf8_lossy(&script("pre-merge-commit", program)),
        SPEC.replace("pre-commit", "pre-merge-commit")
    );
    assert_eq!(
        String::from_utf8_lossy(&script("post-merge", program)),
        SPEC_POST.replace("post-commit", "post-merge")
    );
    assert!(is_script(&text));
    assert!(!is_script(b"#!/bin/sh\nnpx lint-staged\n"));
}

/// The exact text of 11b for `pre-commit` in a shared folder of hooks
/// (D189): the part of ikarita runs only in a repository with the map.
const SPEC_SHARED: &str = r#"#!/bin/sh
# Written by ikarita (shared hook script 2). Do not edit: ikarita writes this file again.
# In a repository with no docs/ikarita/README.md, only the kept hook runs.
running="$(pwd -P):pre-commit"
[ "$IKARITA_HOOK_RUNNING" = "$running" ] && exit 0
IKARITA_HOOK_RUNNING="$running"
export IKARITA_HOOK_RUNNING
here="${0%/*}"
[ "$here" = "$0" ] && here=.
kept="$here/before-ikarita/pre-commit"
if [ -f "$kept" ] && [ -x "$kept" ]; then
  "$kept" "$@" || exit $?
fi
if [ -f docs/ikarita/README.md ]; then
(
set -f; cd -P .; top=$PWD; main=; case "${GIT_DIR:-}" in /*/.git/worktrees/*) main="${GIT_DIR%%/.git/worktrees/*}";; esac; folders=; IFS=:; for folder in $PATH; do case "$folder" in /*) if cd -P "$folder" 2>/dev/null; then until [ . -ef "$top" ] || [ . -ef "$main" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef "$top" ] || [ . -ef "$main" ] || [ ! . -ef .. ]; then :; else folders="${folders:+$folders:}$folder"; fi; fi;; esac; done; unset IFS; cd -P "$top"; PATH="${folders:-/}"
if command -v ikarita >/dev/null 2>&1 && ikarita help hook >/dev/null 2>&1; then
  ikarita hook pre-commit "$@" </dev/null || true
elif [ -x '/home/dev/.cargo/bin/ikarita' ]; then
  '/home/dev/.cargo/bin/ikarita' hook pre-commit "$@" </dev/null || true
elif command -v ikarita >/dev/null 2>&1; then
  ikarita hook pre-commit "$@" </dev/null || true
else
  echo 'ikarita: the map was not updated: the command "ikarita" was not found in your PATH (a folder of this repository does not count). Install it, then run "ikarita map" and commit.' >&2
fi
)
fi
exit 0
"#;

/// The exact text of 11b for `post-commit` in a shared folder of hooks.
const SPEC_SHARED_POST: &str = r#"#!/bin/sh
# Written by ikarita (shared hook script 2). Do not edit: ikarita writes this file again.
# In a repository with no docs/ikarita/README.md, only the kept hook runs.
running="$(pwd -P):post-commit"
[ "$IKARITA_HOOK_RUNNING" = "$running" ] && exit 0
IKARITA_HOOK_RUNNING="$running"
export IKARITA_HOOK_RUNNING
here="${0%/*}"
[ "$here" = "$0" ] && here=.
kept="$here/before-ikarita/post-commit"
if [ -f docs/ikarita/README.md ]; then
(
set -f; cd -P .; top=$PWD; main=; case "${GIT_DIR:-}" in /*/.git/worktrees/*) main="${GIT_DIR%%/.git/worktrees/*}";; esac; folders=; IFS=:; for folder in $PATH; do case "$folder" in /*) if cd -P "$folder" 2>/dev/null; then until [ . -ef "$top" ] || [ . -ef "$main" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef "$top" ] || [ . -ef "$main" ] || [ ! . -ef .. ]; then :; else folders="${folders:+$folders:}$folder"; fi; fi;; esac; done; unset IFS; cd -P "$top"; PATH="${folders:-/}"
if command -v ikarita >/dev/null 2>&1 && ikarita help hook >/dev/null 2>&1; then
  ikarita hook post-commit "$@" </dev/null || true
elif [ -x '/home/dev/.cargo/bin/ikarita' ]; then
  '/home/dev/.cargo/bin/ikarita' hook post-commit "$@" </dev/null || true
fi
)
fi
if [ -f "$kept" ] && [ -x "$kept" ]; then
  "$kept" "$@" || exit $?
fi
exit 0
"#;

#[test]
fn the_shared_script_of_the_spec() {
    let program = Path::new("/home/dev/.cargo/bin/ikarita");
    let text = shared_script("pre-commit", program);
    assert_eq!(String::from_utf8_lossy(&text), SPEC_SHARED);
    assert_eq!(
        String::from_utf8_lossy(&shared_script("post-merge", program)),
        SPEC_SHARED_POST.replace("post-commit", "post-merge")
    );
    assert!(is_script(&text));
    assert!(super::manager::calls(&text, "pre-commit"));
}

/// Hook script 4 for `post-commit` (before the probe of 11b): a script of
/// an earlier version, for a binary that still exists, is written again.
const VERSION_4: &str = r#"#!/bin/sh
# Written by ikarita (hook script 4). Do not edit: ikarita writes this file again.
running="$(pwd -P):post-commit"
[ "$IKARITA_HOOK_RUNNING" = "$running" ] && exit 0
IKARITA_HOOK_RUNNING="$running"
export IKARITA_HOOK_RUNNING
kept="$(dirname "$0")/before-ikarita/post-commit"
if command -v ikarita >/dev/null 2>&1 && ikarita hook post-commit "$@" </dev/null; then
  :
elif [ -x 'BINARY' ]; then
  'BINARY' hook post-commit "$@" </dev/null || true
fi
if [ -f "$kept" ] && [ -x "$kept" ]; then
  "$kept" "$@" || exit $?
fi
exit 0
"#;

#[test]
fn a_script_of_an_earlier_version_is_written_again() {
    use super::plan::{Step, plan_with};
    use std::os::unix::fs::PermissionsExt;
    let folder = std::env::temp_dir().join(format!("setup-older-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    let binary = folder.join("ikarita");
    std::fs::write(&binary, "#!/bin/sh\n").expect("a binary");
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).expect("a mode");
    let older = VERSION_4.replace("BINARY", &binary.display().to_string());
    std::fs::write(folder.join("post-commit"), &older).expect("a script");
    assert!(is_script(older.as_bytes()));
    let planned = plan_with(&folder, "post-commit", Path::new("/other/ikarita"), script);
    assert_eq!(planned.step, Step::Write);
    std::fs::write(folder.join("post-commit"), script("post-commit", &binary)).expect("a script");
    let planned = plan_with(&folder, "post-commit", Path::new("/other/ikarita"), script);
    assert_eq!(planned.step, Step::Nothing);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_quote_in_the_path() {
    let text = script("post-merge", Path::new("/home/it's/bin/ikarita"));
    let text = String::from_utf8_lossy(&text);
    assert!(text.contains("elif [ -x '/home/it'\\''s/bin/ikarita' ]; then\n"));
    assert!(text.contains("ikarita hook post-merge \"$@\""));
}

#[test]
fn the_versions_of_go() {
    use super::ci_job::{compare_go, go_line};
    use std::cmp::Ordering;
    assert_eq!(compare_go("1.22", "1.22.1"), Ordering::Less);
    assert_eq!(compare_go("1.22", "1.22.0"), Ordering::Equal);
    assert_eq!(compare_go("1.23rc1", "1.23"), Ordering::Less);
    assert_eq!(compare_go("1.23rc1", "1.23.0"), Ordering::Less);
    assert_eq!(compare_go("1.23rc2", "1.23rc1"), Ordering::Greater);
    assert_eq!(compare_go("1.23rc1", "1.22.9"), Ordering::Greater);
    assert_eq!(compare_go("1.10", "1.9"), Ordering::Greater);
    assert_eq!(go_line("module example.com/a\n"), "1.16");
    assert_eq!(go_line("module a\n\ngo 1.22.1 // a comment\n"), "1.22.1");
    assert_eq!(go_line("module a\ngodebug x=1\ngo\t1.23rc1\n"), "1.23rc1");
}

#[test]
fn the_path_of_the_go_mod_is_a_yaml_string() {
    use super::ci_job::job_text;
    let text = job_text("0.1.0", Some("tools/my \"sync\"\\x/go.mod"));
    assert!(text.contains("          go-version-file: \"tools/my \\\"sync\\\"\\\\x/go.mod\"\n"));
    let text = job_text("0.1.0", Some("tools/a b/go.mod"));
    assert!(text.contains("go-version-file: \"tools/a b/go.mod\"\n"));
    assert!(!job_text("0.1.0", None).contains("setup-go"));
}

#[test]
fn the_go_mod_with_the_highest_version() {
    use super::ci_job::go_mod_of;
    use ikarita_model::Map;
    let folder = std::env::temp_dir().join(format!("setup-go-{}", std::process::id()));
    let files = [
        ("go.mod", "module a\ngo 1.22\n"),
        ("b/go.mod", "module b\ngo 1.22.1\n"),
        ("c/go.mod", "module c\ngo 1.22.1\n"),
        ("d/go.mod", "module d\n"),
    ];
    for (path, text) in files {
        let full = folder.join(path);
        std::fs::create_dir_all(full.parent().expect("a folder")).expect("a folder");
        std::fs::write(full, text).expect("a file");
    }
    let parts: Vec<String> = files
        .iter()
        .map(|(path, _)| {
            format!(
                r#"{{"name":"go-module:{path}","kind":"go-module","role":"app","form":"cut","word":"Go module","label":"x","parent":null,"outputs":[],"description":null,"facts":[],"tags":[],"entryPoints":[],"pages":[],"code":{{"path":"{path}","line":null}},"span":null,"files":[]}}"#
            )
        })
        .collect();
    let map: Map = serde_json::from_str(&format!(
        r#"{{"format":2,"parts":[{}],"relations":[],"notLookedFor":[],"leftOut":[],"notRead":[]}}"#,
        parts.join(",")
    ))
    .expect("a map");
    assert_eq!(go_mod_of(&folder, &map).as_deref(), Some("b/go.mod"));
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_failed_write_of_the_script_moves_the_kept_hook_back() {
    use super::kept::write_with_kept;
    use std::os::unix::fs::symlink;
    let hooks = std::env::temp_dir().join(format!("setup-kept-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&hooks);
    std::fs::create_dir_all(&hooks).expect("a folder");
    let fail = |_: &Path, _: &Path, _: &[u8]| -> std::io::Result<()> {
        Err(std::io::Error::other("injected"))
    };
    // A regular hook of the repository.
    std::fs::write(hooks.join("pre-commit"), "#!/bin/sh\nexit 1\n").expect("a hook");
    let file = hooks.join("pre-commit");
    let result = write_with_kept(&hooks, &file, "pre-commit", b"script", false, true, &fail);
    assert!(result.is_err());
    assert_eq!(
        std::fs::read_to_string(&file).expect("the hook is back"),
        "#!/bin/sh\nexit 1\n"
    );
    assert!(std::fs::symlink_metadata(hooks.join("before-ikarita/pre-commit")).is_err());
    // A link of the repository comes back as the same link.
    symlink("dispatch", hooks.join("post-merge")).expect("a link");
    let file = hooks.join("post-merge");
    let result = write_with_kept(&hooks, &file, "post-merge", b"script", false, true, &fail);
    assert!(result.is_err());
    assert_eq!(
        std::fs::read_link(&file).expect("the link is back"),
        Path::new("dispatch")
    );
    assert!(std::fs::symlink_metadata(hooks.join("before-ikarita/post-merge")).is_err());
    let _ = std::fs::remove_dir_all(&hooks);
}
