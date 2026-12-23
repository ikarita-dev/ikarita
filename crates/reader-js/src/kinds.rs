//! The kinds of the parts of the TypeScript and JavaScript reader (19a,
//! 19b; D204, D220): an App, its folders and its code files, and the job
//! of a route of `vercel.json` (21c).

use ikarita_model::{PartKind, Role, STATIC_FOLDER};

/// An App: a package, a Worker project, a plain website or a program
/// (19a). Its reader gives each App a more exact word ("The word").
pub const JS_APP: PartKind = PartKind::new("js-app", Role::App, "JavaScript program");
/// A folder between the App folder and a kept code file (19b).
pub const JS_FOLDER: PartKind = PartKind::new("js-folder", Role::Inside, "folder");
/// A kept code file (19b).
pub const JS_FILE: PartKind = PartKind::new("js-file", Role::Inside, "JavaScript file");

/// A route of the `crons` of a `vercel.json` (21c).
pub const VERCEL_CRON: PartKind = PartKind::new("vercel-cron", Role::Job, "Vercel cron job");

/// Each kind of the reader; the static folder is a kind of the model, which
/// each reader of a website shares (28a).
pub(crate) const KINDS: &[PartKind] = &[JS_APP, JS_FOLDER, JS_FILE, VERCEL_CRON, STATIC_FOLDER];
