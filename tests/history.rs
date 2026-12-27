//! The tests of the change view (13a, 13b; step 16 of 16c): the looks, the
//! compared point, the map of a commit and its cache, and the age of each
//! description, through the library functions that `open` calls, in real
//! git repositories with the isolated setting of 16b.

// The tests start git as a person does; only the code of the tool must
// start each program through `ikarita-exec` (16a).
#![allow(clippy::disallowed_types)]

#[allow(dead_code)]
#[path = "commands/harness.rs"]
mod harness;

#[allow(dead_code)]
#[path = "commands/executable.rs"]
mod executable;

mod history {
    pub mod ages;
    pub mod ages_cache;
    pub mod ages_older_head;
    pub mod ages_one_pass;
    pub mod ages_uncommitted;
    pub mod kept_files;
    pub mod looks;
    pub mod old_map;
    pub mod old_map_cache;
    pub mod point;
    pub mod point_many;
    pub mod support;
    pub mod unread;
}
