//! What happens to a record (33h): the callbacks, the validators and the
//! records that go away with it, by the event that runs them.

use ikarita_model::Stop;

use super::super::classes::Role;
use super::super::{Steps, names};
use super::{Follow, Form, Here, Value};
use crate::parse::{Chain, Macro, Root};

impl<'f> Follow<'f> {
    /// The steps from each event of a model to its callbacks, and to the
    /// records that go away with it.
    pub(super) fn events(&self, path: &'f str, steps: &mut Steps) {
        for (event, too) in names::EVENTS {
            let from = Stop::member(path, event);
            steps.add(&from, Stop::member(path, ""), true);
            if let Some(too) = too {
                steps.add(&from, Stop::member(path, too), true);
            }
            // `create!` in a module saves an object of the class with it.
            let users = self.classes.users(path);
            for user in users {
                steps.add(&from, Stop::member(user, event), users.len() == 1);
            }
        }
        let this = Value {
            path,
            form: Form::One,
            sure: true,
            is_new: None,
        };
        let macros = self.classes.macros(path).into_iter();
        for (_, own) in macros.filter(|(_, own)| own.within.is_none()) {
            for event in names::hooked(&own.name, own.option("on").unwrap_or_default()) {
                let from = Stop::member(path, event);
                for name in &own.args {
                    if let Some((owner, _)) = self.classes.method(path, name) {
                        steps.add(&from, Stop::member(owner, name), true);
                    }
                }
            }
            if own.name.starts_with("validates") {
                self.validators(path, own, steps);
            }
            let dependent = own.option("dependent").and_then(<[String]>::first);
            if dependent.is_some_and(|own| own == "destroy")
                && let Some(name) = own.args.first()
                && let Some(value) = self.association(this, name, &mut |_, _| {})
            {
                let from = Stop::member(path, names::DESTROY);
                steps.add(&from, Stop::member(value.path, names::DESTROY), true);
            }
        }
    }

    /// `validates :name, username: true` runs `UsernameValidator`, and
    /// `validates_with PriceValidator` runs this class.
    fn validators(&self, path: &str, own: &Macro, steps: &mut Steps) {
        let rules = &self.context.rules[self.at];
        let keys = own.options.iter();
        let keys = keys.map(|(key, _)| format!("{}Validator", rules.camel(key)));
        // `validates :short_id` names a value, and not the class `ShortId`.
        let classes = own.args.iter().filter(|name| {
            let mut letters = name.trim_start_matches("::").chars();
            letters.next().is_some_and(char::is_uppercase)
        });
        for name in keys.chain(classes.cloned()) {
            if let Some(to) = self.classes.exact(&name) {
                for method in ["", "validate_each", "validate"] {
                    let from = Stop::member(path, names::VALID);
                    steps.add(&from, Stop::member(to, method), true);
                }
            }
        }
    }

    /// True for a class that the body of a model only names to check the
    /// values: it runs when a record is checked, not for each use.
    pub(super) fn only_validates(&self, here: &Here<'_>, chain: &Chain) -> bool {
        let Root::Const(name) = &chain.root else {
            return false;
        };
        let class = self
            .classes
            .get(here.path)
            .filter(|own| here.member.name.is_empty() && !here.view && own.role == Role::Model);
        class.is_some_and(|class| {
            let mut own = class.file.inside.macros.iter();
            own.any(|own| own.name == "validates_with" && own.args.contains(name))
        })
    }
}
