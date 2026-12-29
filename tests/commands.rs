//! The tests of the commands (10e, 16b): they run the built binary, as a
//! person, an agent or CI does, in temporary git repositories that each
//! test makes, with the isolated environment of 16b.

// The tests start the binary and git as a person does; only the code of
// the tool must start each program through `ikarita-exec` (16a).
#![allow(clippy::disallowed_types)]

mod commands {
    pub mod check;
    pub mod comment;
    pub mod comment_job;
    pub mod comment_link;
    pub mod comment_post;
    pub mod executable;
    pub mod fleet;
    pub mod folder;
    pub mod git_environment;
    pub mod github;
    pub mod harness;
    pub mod help;
    pub mod help_describe;
    pub mod hostile;
    pub mod index_stays;
    pub mod json;
    pub mod kept_replies;
    pub mod long_form;
    pub mod map;
    pub mod map_folder_edges;
    pub mod messages;
    pub mod names;
    pub mod no_commit;
    pub mod open;
    pub mod open_change;
    pub mod open_leaves;
    pub mod open_links;
    pub mod open_map_older;
    pub mod open_secret;
    pub mod open_service;
    pub mod open_snapshot;
    pub mod open_tree;
    pub mod other_repository;
    pub mod other_repository_case;
    pub mod pages_to_check;
    pub mod parse_child;
    pub mod process;
    pub mod readers;
    pub mod repository_edges;
    pub mod root_not_utf8;
    pub mod safety;
    pub mod served;
    pub mod served_ages;
    pub mod served_early_late;
    pub mod share;
    pub mod signals;
    pub mod skill;
    pub mod skill_errors;
    pub mod skill_first_map;
    pub mod skill_map;
    pub mod streams;
    pub mod workspace_edges;
}
