//! The search of a program by the texts that git runs with `sh` (11b,
//! D1082): the hook scripts, the line of a hook manager and the merge driver.
//! A file of the repository must not run as the tool at each commit. So the
//! texts first take out each folder of the `PATH` that is empty or relative,
//! or that is in the repository (`npm run` puts
//! `<repository>/node_modules/.bin` there), as `ikarita_exec::search_path`
//! does. The result of `command -v` is no help: some shells make it absolute.

/// The commands for `sh` that leave only the folders outside of the repository
/// in the `PATH`. Git runs the three texts at the top of the working folder;
/// in a linked worktree, `GIT_DIR` names the main one. They go from each
/// folder up to `/` and compare the folders themselves (`-ef`), so a link or
/// another case of the letters hides nothing. A folder whose way up is closed is
/// left out: nobody knows where it is. They start no program. They
/// hold no `'`, and each `%` is `%%`, which is one for git in a driver and the
/// same for `sh`. With no such folder the `PATH` is `/`: an empty one names the
/// current folder. They change the options and the folder of the shell: each
/// text runs them in a shell of its own.
pub const ONLY_OUTSIDE: &str = "set -f; cd -P .; top=$PWD; main=; case \"${GIT_DIR:-}\" in /*/.git/worktrees/*) main=\"${GIT_DIR%%/.git/worktrees/*}\";; esac; folders=; IFS=:; for folder in $PATH; do case \"$folder\" in /*) if cd -P \"$folder\" 2>/dev/null; then until [ . -ef \"$top\" ] || [ . -ef \"$main\" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef \"$top\" ] || [ . -ef \"$main\" ] || [ ! . -ef .. ]; then :; else folders=\"${folders:+$folders:}$folder\"; fi; fi;; esac; done; unset IFS; cd -P \"$top\"; PATH=\"${folders:-/}\"";

#[cfg(test)]
mod tests;
