//! What the way of an address of a CakePHP or Laravel app does not follow (35a): the card of each address says it, also when the map found no gap.

use ikarita_model::WayLimits;

const LIMITS: [&str; 8] = [
    "the code before each address: sign-in, permissions, middleware",
    "events and jobs that this code starts",
    "code that the app chooses only when it runs",
    "queries that the page itself starts",
    "rows that the database or an association deletes with others",
    "tables that only SQL text names, or a rule for each query of a model",
    "relations of an object when the code does not say its type",
    "a service that a package calls: its card names the files",
];

pub(crate) fn way_limits() -> WayLimits {
    WayLimits {
        left_out: LIMITS.into_iter().map(str::to_owned).collect(),
        builders: Vec::new(),
        start: None,
        nearest: false,
    }
}
