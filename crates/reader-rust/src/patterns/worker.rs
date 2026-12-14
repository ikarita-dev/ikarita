//! The pattern `worker-event` (04d, "Worker handlers"): a function with
//! the attribute `#[event(...)]` or `#[worker::event(...)]` whose
//! arguments hold `fetch`, `scheduled` or `queue`.

use syn::visit::{self, Visit};
use syn::{Attribute, ImplItemFn, ItemFn};

use ikarita_model::{Budget, Gives, Interface, PatternFound, PatternItem, Place};

use super::syntax::{arguments, attr_is, attr_line, has_word};
use super::{RustPattern, Summary};

/// The handlers that give an entry point.
const HANDLERS: [&str; 3] = ["fetch", "scheduled", "queue"];

pub(crate) struct WorkerEvent;

impl RustPattern for WorkerEvent {
    fn id(&self) -> &'static str {
        "worker-event"
    }

    fn gives(&self) -> Gives {
        Gives::Entry(Interface::Worker)
    }

    fn library(&self) -> &'static str {
        "worker"
    }

    fn summary(&self, path: &str, syntax: &syn::File) -> Summary {
        let mut budget = Budget::default();
        let mut events = Events {
            path,
            found: PatternFound::default(),
            budget: &mut budget,
        };
        events.visit_file(syntax);
        let found = events.found;
        Summary::of_items(found, &budget)
    }
}

struct Events<'a> {
    path: &'a str,
    found: PatternFound,
    budget: &'a mut Budget,
}

impl Events<'_> {
    fn function(&mut self, attrs: &[Attribute]) {
        for attr in attrs
            .iter()
            .filter(|attr| attr_is(attr, &[&["event"], &["worker", "event"]]))
        {
            let tokens = arguments(attr);
            for handler in HANDLERS.iter().filter(|word| has_word(&tokens, word)) {
                if self.budget.item(handler.len()) {
                    self.found.items.push(PatternItem {
                        label: (*handler).to_owned(),
                        place: Place::line(self.path, attr_line(attr)),
                    });
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for Events<'_> {
    fn visit_item_fn(&mut self, item: &'ast ItemFn) {
        self.function(&item.attrs);
        visit::visit_item_fn(self, item);
    }

    fn visit_impl_item_fn(&mut self, item: &'ast ImplItemFn) {
        self.function(&item.attrs);
        visit::visit_impl_item_fn(self, item);
    }
}

#[cfg(test)]
mod tests {
    use crate::patterns::{lines, unit_of};

    use super::*;

    #[test]
    fn each_handler_and_not_the_others() {
        let text = r#"
#[event(fetch)]
async fn fetch(req: HttpRequest, env: Env, _ctx: Context) -> Result<Response<Body>> { todo!() }
#[worker::event(scheduled)]
async fn nightly(event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {}
#[event(queue, respond_with_errors)]
async fn work() {}
#[event(start)]
fn start() {}
#[event(email)]
fn email() {}
#[other::event(fetch)]
fn other() {}
#[cfg(test)]
#[event(fetch)]
fn in_test() {}
"#;
        let unit = unit_of("w", &[("src/lib.rs", text)]);
        assert_eq!(
            lines(&WorkerEvent.find(&unit, &mut Budget::default())),
            [
                "fetch src/lib.rs:2",
                "queue src/lib.rs:6",
                "scheduled src/lib.rs:4"
            ]
        );
    }

    #[test]
    fn the_pattern_stops_at_its_budget() {
        let unit = unit_of(
            "x",
            &[(
                "src/lib.rs",
                "#[event(fetch)]\nfn a() {}\n#[event(queue)]\nfn b() {}\n",
            )],
        );
        let mut budget = Budget::new(1, 100, 100);
        let found = WorkerEvent.find(&unit, &mut budget);
        assert_eq!(found.items.len(), 1);
        assert!(budget.is_spent());
    }
}
