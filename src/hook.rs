//! `<name> hook <event>` (10c, 11a): only for the hook scripts of the
//! tool and the lines that a repository with its own folder of hooks adds
//! (D121). It makes the map of the commit that git makes, and replaces a
//! merge commit or one cherry-pick or one revert (D120). It always exits
//! 0, never stops a commit (D73), and prints at most one failure line.

mod agents;
mod events;
mod folder;
mod job;
mod replace;

use serde::Serialize;

use crate::commands::Run;
use crate::compare::Action;
use crate::defects::caught;
use crate::messages::{EVENTS, commit_not_replaced, hook_failed, index_not_updated};
use crate::output::{Warning, json_document};
use events::{Failure, State, run_event};

#[derive(Serialize)]
struct FileAction<'a> {
    path: &'a str,
    action: &'static str,
}

#[derive(Serialize)]
struct ReplacedCommit<'a> {
    old: &'a str,
    new: &'a str,
}

#[derive(Serialize)]
struct HookResult<'a> {
    event: Option<&'a str>,
    files: Vec<FileAction<'a>>,
    replaced: Option<ReplacedCommit<'a>>,
    warnings: &'a [Warning],
}

/// Runs the hook of the event (the first word), with the arguments of git
/// after it. Gives the exit code: always 0. An unknown event does nothing.
pub fn hook(run: &mut Run, words: &[String], json: bool) -> i32 {
    let event = words.first().map(String::as_str);
    let mut state = State::default();
    if let Some(event) = event.filter(|event| EVENTS.contains(event)) {
        // A defect of the tool must not stop the commit (D73).
        let done = caught(|| run_event(run, event, &words[1..], &mut state));
        match done.unwrap_or_else(|error| Err(Failure::Map(error))) {
            Ok(()) => {}
            Err(Failure::Map(error)) => run.output.warning(hook_failed(&error)),
            Err(Failure::Replace { commit, reason }) => {
                run.output.warning(commit_not_replaced(&commit, &reason));
            }
            Err(Failure::Index {
                commit,
                reason,
                paths,
            }) => run
                .output
                .warning(index_not_updated(&commit, &reason, &paths)),
        }
    }
    if json {
        let result = HookResult {
            event,
            files: state
                .files
                .iter()
                .filter(|(_, action)| *action != Action::Unchanged)
                .map(|(path, action)| FileAction {
                    path,
                    action: action.word(),
                })
                .collect(),
            replaced: state.replaced.as_ref().map(|replaced| ReplacedCommit {
                old: &replaced.old,
                new: &replaced.new,
            }),
            warnings: run.output.warnings(),
        };
        let text = json_document("hook", &result);
        run.output.result(&text);
    }
    0
}
