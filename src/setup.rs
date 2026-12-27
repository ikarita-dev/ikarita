//! The setup of freshness (11b, 11c): the hook scripts and their
//! installation, the merge setting, the check of the hooks (D121), and the
//! CI job file. `map`, `check`, `open` and `share` repair the setup and
//! check the hooks before their own work; the first `map` does the whole
//! setup after it wrote the map. `hooks` writes the hooks into a shared
//! folder of hooks when a person runs it (see `shared`, D188 to D190).

pub mod ci_job;
pub mod comment_job;
mod driver;
mod install;
pub mod kept;
mod lock;
mod manager;
mod plan;
mod probe;
pub mod safe_write;
pub mod script;
pub mod search_path;
pub mod shared;

use std::ffi::OsString;
use std::fs;
use std::path::Path;

pub use install::install;
pub use probe::{HookState, Report, check_hooks};

use crate::commands::{SetupAction, readme_path};
use crate::folder::{is_own, real_folders};
use crate::guarded::start_inside;
use crate::output::Output;
use crate::repository::Repository;
use crate::skill::home;

/// True when `CI` or `GITHUB_ACTIONS` is `true`: then no command installs
/// or checks a hook (11b, D68, D121).
#[must_use]
pub fn in_ci(env: &[(OsString, OsString)]) -> bool {
    ["CI", "GITHUB_ACTIONS"].iter().any(|name| {
        env.iter()
            .rev()
            .find(|(key, _)| key == name)
            .is_some_and(|(_, value)| value == "true")
    })
}

/// True when the repository uses the tool (11b): `docs/<name>/README.md`
/// is a regular file at the top of the worktree, inside real folders, and
/// has the key `x-<name>-format` in its header.
#[must_use]
pub fn uses_tool(root: &Path) -> bool {
    let readme = readme_path();
    let full = root.join(&readme);
    fs::symlink_metadata(&full).is_ok_and(|meta| meta.is_file())
        && real_folders(root, &readme)
        && start_inside(root, &readme).is_some_and(|bytes| is_own("README.md", &bytes))
}

/// The two steps before the work of a command (11b, "When the tool
/// touches the hooks"): the installation (when `install` is true; not with
/// `map --dry-run`) and the check of the hooks, which reports as `report`
/// says (D188). Nothing in CI, and nothing in a repository that does not
/// use the tool.
pub fn repair(
    repository: &Repository,
    env: &[(OsString, OsString)],
    output: &mut Output,
    install_too: bool,
    report: Report,
) -> (Vec<SetupAction>, HookState) {
    if in_ci(env) || !uses_tool(&repository.root) {
        return (Vec::new(), HookState::not_checked());
    }
    let actions = if install_too {
        install(repository, output, false)
    } else {
        Vec::new()
    };
    let home = home(env, &repository.root);
    let hooks = check_hooks(repository, output, report, home.as_deref());
    (actions, hooks)
}

#[cfg(test)]
mod tests;
