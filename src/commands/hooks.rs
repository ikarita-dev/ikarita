//! `<name> hooks` (11b, "The command hooks", D188 to D190): makes the git
//! hooks that git uses in this repository run the tool. In the folder of
//! the clone it is the installation of the setup. In a shared folder of
//! `core.hooksPath` outside the worktree it writes the shared script of
//! the tool, which keeps the hook that was there; only this command
//! writes there. In a folder inside the worktree or of a hook manager it
//! writes nothing, and prints the line to add for each event. A second
//! run changes nothing.

use ikarita_model::NAME;
use serde::Serialize;

use super::{Run, SetupAction};
use crate::errors::ErrorMessage;
use crate::messages::of_git;
use crate::output::{Warning, json_document};
use crate::repository::Repository;
use crate::setup::shared::{HooksFolder, hooks_folder, install_shared, shown_folder, shown_path};
use crate::setup::{Report, check_hooks, install};
use crate::shown::shown;
use crate::skill::home;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HooksResult<'a> {
    folder: String,
    shared: bool,
    setup: Vec<SetupAction>,
    hooks: &'static str,
    hooks_missing: Vec<String>,
    warnings: &'a [Warning],
}

/// Runs `hooks`. Gives the exit code: 0 when each hook calls the tool,
/// 1 when a person must add a line that it printed.
///
/// # Errors
///
/// The common errors of a command in a repository.
pub fn hooks(run: &mut Run, json: bool) -> Result<i32, ErrorMessage> {
    let repository = Repository::open(run.folder, run.env)?;
    let root = &repository.root;
    let home = home(run.env, run.folder);
    let place = hooks_folder(&repository).map_err(|error| of_git(&error))?;
    let mut setup = Vec::new();
    if let HooksFolder::Shared(folder) = &place {
        setup = install_shared(&repository, run.output, folder);
    }
    // The hooks of the clone, or with `core.hooksPath` only the merge
    // setting (11b, "Installing the hooks").
    setup.extend(install(&repository, run.output, false));
    let state = check_hooks(&repository, run.output, Report::Lines, home.as_deref());
    let code = i32::from(!state.missing.is_empty());
    if json {
        let result = HooksResult {
            folder: shown_path(root, place.path()),
            shared: matches!(place, HooksFolder::Shared(_)),
            setup,
            hooks: state.hooks,
            hooks_missing: state.missing,
            warnings: run.output.warnings(),
        };
        run.output.result(&json_document("hooks", &result));
    } else {
        let folder = shown(&shown_folder(root, place.path(), home.as_deref()));
        let text = if code == 0 {
            format!("The git hooks in {folder} run {NAME}. The map updates at each commit.\n")
        } else {
            format!(
                "The git hooks in {folder} do not all run {NAME}. Add the lines above, then run \"{NAME} hooks\" again.\n"
            )
        };
        run.output.result(&text);
    }
    Ok(code)
}
