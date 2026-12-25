//! The kinds of the parts of the Ruby reader (27a, 27b; D204, D402): an
//! App, its folders and its code files; and the jobs of the declared
//! schedules (27e, D418).

use ikarita_model::{CONFIG_FOLDER, PartKind, ROUTE_FILE, Role, STATIC_FOLDER, TEMPLATE_FOLDER};

/// An App: a gem, a Rails app, a Rack app or a Ruby program (27a). Its
/// reader gives each App a more exact word ("The word").
pub const RUBY_APP: PartKind = PartKind::new("ruby-app", Role::App, "Ruby program");
/// A folder between the App folder and a kept code file (27b).
pub const RUBY_FOLDER: PartKind = PartKind::new("ruby-folder", Role::Inside, "folder");
/// A kept code file (27b).
pub const RUBY_FILE: PartKind = PartKind::new("ruby-file", Role::Inside, "Ruby file");

/// A task of `config/recurring.yml` of Solid Queue (27e).
pub const RECURRING_TASK: PartKind = PartKind::new("recurring-task", Role::Job, "recurring task");
/// A job of the schedule of sidekiq-cron or sidekiq-scheduler (27e).
pub const SIDEKIQ_CRON: PartKind = PartKind::new("sidekiq-cron", Role::Job, "Sidekiq cron job");
/// An `every` block of `config/schedule.rb` of whenever (27e).
pub const WHENEVER_JOB: PartKind = PartKind::new("whenever-job", Role::Job, "whenever job");

/// Each kind of the reader; the last ones are kinds of the model, which the
/// readers share (28a, 33b).
pub(crate) const KINDS: &[PartKind] = &[
    RUBY_APP,
    RUBY_FOLDER,
    RUBY_FILE,
    RECURRING_TASK,
    SIDEKIQ_CRON,
    WHENEVER_JOB,
    STATIC_FOLDER,
    ROUTE_FILE,
    TEMPLATE_FOLDER,
    CONFIG_FOLDER,
];
