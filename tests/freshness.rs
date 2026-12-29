//! The tests of freshness (11c "Tests", 10e "The hooks" and "The hook",
//! 16b): real git repositories that the tests make in a temporary folder,
//! with the built binary in the hook scripts.

// The tests start the binary and git as a person does; only the code of
// the tool must start each program through `ikarita-exec` (16a).
#![allow(clippy::disallowed_types)]

#[allow(dead_code)]
#[path = "commands/harness.rs"]
mod harness;

#[allow(dead_code)]
#[path = "commands/executable.rs"]
mod executable;

mod freshness {
    pub mod agents;
    pub mod check_hooks;
    pub mod check_limits;
    pub mod comment_job;
    pub mod comments;
    pub mod describe;
    pub mod description_file;
    pub mod descriptions;
    pub mod descriptions_kinds;
    pub mod events;
    pub mod facts;
    pub mod hook_command;
    pub mod identity;
    pub mod ignored;
    pub mod index;
    pub mod install;
    pub mod job_upgrade;
    pub mod kept;
    pub mod kept_descriptions;
    pub mod links_in_a_clone;
    pub mod managers;
    pub mod map_ignore_file;
    pub mod merge_setting;
    pub mod merges;
    pub mod nothing_silent;
    pub mod old_text;
    pub mod old_text_request;
    pub mod old_tool;
    pub mod page;
    pub mod picks;
    pub mod real_managers;
    pub mod relative_path;
    pub mod review;
    pub mod setup;
    pub mod shared;
    pub mod signed;
    pub mod source_build;
    pub mod support;
    pub mod to_commit;
}
