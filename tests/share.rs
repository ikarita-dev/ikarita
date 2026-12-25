//! The tests of the share service against its local Workers runtime
//! (16b, "The share service"): `wrangler dev` in local mode, with a local
//! bucket, on `localhost`; and the tests of `share` and `unshare` against
//! it (14c, "Tests"). They need Node.js, `npm ci` in `share-service/`
//! and `worker-build`, so they are not in `cargo test`: run them with
//! `cargo test --test share` (the job `service`). No test sends a request
//! to a service that is not on `localhost`.

// The tests start wrangler and kill its process group, as a person does;
// only the code of the tool must start each program through
// `ikarita-exec` (16a).
#![allow(clippy::disallowed_types)]

#[allow(dead_code)]
#[path = "commands/harness.rs"]
mod harness;

#[path = "commands/no_commit.rs"]
mod no_commit;

mod share {
    pub mod api;
    pub mod cors;
    pub mod expiry;
    pub mod fake;
    pub mod http;
    pub mod pages;
    pub mod prepared;
    pub mod service;
    pub mod share_errors;
    pub mod share_link;
    pub mod share_names;
    pub mod share_tables;
    pub mod tool;
    pub mod unshare;
}
