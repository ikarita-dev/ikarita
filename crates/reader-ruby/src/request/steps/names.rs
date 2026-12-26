//! The names that Rails gives to its own methods (33h): what a call of a
//! model gives, and which calls save a record.

/// What a call gives.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Gives {
    One,
    Many,
}

const ONE: [&str; 24] = [
    "find",
    "find_by",
    "find_by!",
    "find_sole_by",
    "sole",
    "first",
    "first!",
    "last",
    "last!",
    "second",
    "third",
    "take",
    "take!",
    "sample",
    "new",
    "build",
    "create",
    "create!",
    "find_or_create_by",
    "find_or_create_by!",
    "create_or_find_by",
    "find_or_initialize_by",
    "first_or_create",
    "authenticate_by",
];
const MANY: [&str; 38] = [
    "all",
    "where",
    "not",
    "or",
    "and",
    "order",
    "reorder",
    "reverse_order",
    "limit",
    "offset",
    "includes",
    "preload",
    "eager_load",
    "joins",
    "left_joins",
    "left_outer_joins",
    "group",
    "having",
    "select",
    "distinct",
    "merge",
    "unscope",
    "unscoped",
    "none",
    "readonly",
    "lock",
    "from",
    "references",
    "rewhere",
    "excluding",
    "without",
    "in_order_of",
    "page",
    "per",
    "reject",
    "sort_by",
    "to_a",
    "load",
];
const SAME: [&str; 17] = [
    "tap",
    "reload",
    "becomes",
    "becomes!",
    "presence",
    "dup",
    "clone",
    "itself",
    "freeze",
    "decorate",
    "with",
    "set",
    "then",
    "compact",
    "uniq",
    "reverse",
    "take_while",
];
/// The calls that give each record to their block.
const EACH: [&str; 6] = [
    "find_each",
    "each",
    "each_with_index",
    "in_batches",
    "find_in_batches",
    "each_with_object",
];
const RUNS: [&str; 9] = [
    "perform_later",
    "perform_now",
    "perform_async",
    "perform_in",
    "perform_at",
    "perform",
    "perform_all_later",
    "perform_bulk",
    "push_bulk",
];
pub(super) fn of_model(name: &str) -> Option<Gives> {
    if ONE.contains(&name) || name.starts_with("find_by_") {
        Some(Gives::One)
    } else if MANY.contains(&name) || EACH.contains(&name) {
        Some(Gives::Many)
    } else {
        None
    }
}

pub(super) fn is_same(name: &str) -> bool {
    SAME.contains(&name)
}

pub(super) fn runs(name: &str) -> bool {
    RUNS.contains(&name)
}

/// What happens to a record: each one runs its own callbacks.
pub(super) const VALID: &str = "on valid";
pub(super) const SAVE: &str = "on save";
pub(super) const CREATE: &str = "on create";
pub(super) const UPDATE: &str = "on update";
pub(super) const DESTROY: &str = "on destroy";
/// `touch` runs no validation and no `before_save`.
const TOUCH: &str = "on touch";
/// Each one, with the one that it always runs too. A call says if it checks
/// the record: `save(validate: false)` does not.
pub(super) const EVENTS: [(&str, Option<&str>); 6] = [
    (VALID, None),
    (SAVE, None),
    (CREATE, Some(SAVE)),
    (UPDATE, Some(SAVE)),
    (DESTROY, None),
    (TOUCH, None),
];

/// The events of a call on a model, each with `false` when the code does not
/// say it. `is_new` is what the code says of the record.
pub(super) fn events(name: &str, is_new: Option<bool>) -> &'static [(&'static str, bool)] {
    match (name.trim_end_matches('!'), is_new) {
        ("save", Some(true)) => &[(CREATE, true), (VALID, true)],
        ("save", Some(false)) | ("update", _) => &[(UPDATE, true), (VALID, true)],
        ("save", None) => &[
            (SAVE, true),
            (CREATE, false),
            (UPDATE, false),
            (VALID, true),
        ],
        ("create" | "first_or_create" | "find_or_create_by" | "create_or_find_by", _) => {
            &[(CREATE, true), (VALID, true)]
        }
        // It checks nothing.
        ("update_attribute", _) => &[(UPDATE, true)],
        ("touch", _) => &[(TOUCH, true)],
        ("destroy" | "destroy_all" | "destroy_by", _) => &[(DESTROY, true)],
        ("valid?" | "invalid?" | "validate", _) => &[(VALID, true)],
        _ => &[],
    }
}

/// The events that a macro of a model runs its methods for; `on` is its
/// option.
pub(super) fn hooked(name: &str, on: &[String]) -> Vec<&'static str> {
    let own: Vec<&str> = [CREATE, UPDATE, DESTROY]
        .into_iter()
        .filter(|event| on.iter().any(|on| event.ends_with(on.as_str())))
        .collect();
    let all: &[&str] = match name {
        "validate" | "validates" | "before_validation" | "after_validation" => &[VALID],
        "before_save" | "around_save" | "after_save" | "after_save_commit" => &[SAVE],
        "before_create" | "around_create" | "after_create" | "after_create_commit" => &[CREATE],
        "before_update" | "around_update" | "after_update" | "after_update_commit" => &[UPDATE],
        "after_touch" => &[TOUCH],
        "before_destroy" | "around_destroy" | "after_destroy" | "after_destroy_commit" => {
            &[DESTROY]
        }
        "after_commit" | "after_rollback" => &[SAVE, DESTROY, TOUCH],
        _ => return Vec::new(),
    };
    if own.is_empty() { all.to_vec() } else { own }
}

/// True for a call that gives a new record, false for one of the database,
/// `None` for a call that gives one of the two.
pub(super) fn is_new(name: &str) -> Option<bool> {
    let name = name.trim_end_matches('!');
    match name {
        "new" | "build" => Some(true),
        _ if name.contains("_or_") => None,
        _ => Some(false),
    }
}
