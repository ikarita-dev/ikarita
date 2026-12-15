//! The tests of the share service against its local Workers runtime
//! (16b, "The share service"): `wrangler dev` in local mode, with a local
//! bucket, on `localhost`. They need Node.js, `npm ci` in `share-service/`
//! and `worker-build`, so they are not in `cargo test`: run them with
//! `cargo test --test share` (the job `service`).

// The tests start wrangler and kill its process group, as a person does;
// only the code of the tool must start each program through
// `ikarita-exec` (16a).
#![allow(clippy::disallowed_types)]

mod share {
    pub mod api;
    pub mod expiry;
    pub mod http;
    pub mod service;
}
