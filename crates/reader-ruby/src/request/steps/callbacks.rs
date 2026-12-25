//! The callbacks of the controllers (33h): the methods that run around each
//! action, with `only:`, `except:` and the skips, and the handlers of errors.

use std::collections::BTreeSet;

use ikarita_model::Stop;

use super::super::Answer;
use super::Steps;
use super::classes::Classes;
use super::follow::Follow;
use crate::parse::Macro;

/// The kind of a callback of an action.
fn is_callback(name: &str) -> bool {
    let name = name.strip_prefix("prepend_").unwrap_or(name);
    let name = name.strip_prefix("append_").unwrap_or(name);
    matches!(name, "before_action" | "after_action" | "around_action")
}

fn is_skip(name: &str) -> bool {
    name.starts_with("skip_") && name.ends_with("_action")
}

/// True when the options of a callback let it run for an action.
fn covers(own: &Macro, action: &str) -> bool {
    let has = |key: &str| {
        let names = own.option(key)?;
        // A list that is no fixed text can have each action.
        (!names.is_empty()).then(|| names.iter().any(|name| name == action))
    };
    has("only").unwrap_or(true) && !has("except").unwrap_or(false)
}

fn is_conditional(own: &Macro) -> bool {
    own.option("if").is_some() || own.option("unless").is_some()
}

/// The steps from each action of a route to its callbacks.
pub(super) fn of_routes(follow: &Follow<'_>, answers: &[&Answer], steps: &mut Steps) {
    let mut seen = BTreeSet::new();
    for answer in answers {
        let action = answer.action.as_deref().unwrap_or_default();
        if seen.insert((&answer.file, action)) {
            of_action(follow, &answer.file, action, steps);
        }
    }
}

/// The callbacks that run around an action, each with `false` when a
/// condition can skip it.
pub(super) fn running<'f>(classes: &Classes<'f>, path: &str, action: &str) -> Vec<(&'f str, bool)> {
    let macros = classes.macros(path);
    let mut run: Vec<(&'f str, bool)> = Vec::new();
    let skip = |own: &Macro, given: &Macro, run: &mut Vec<(&'f str, bool)>| {
        if !covers(given, action) {
            return;
        }
        for name in &own.args {
            if is_conditional(given) {
                // The skip does not always apply.
                run.iter_mut()
                    .filter(|(own, _)| own == name)
                    .for_each(|own| own.1 = false);
            } else {
                run.retain(|(own, _)| own != name);
            }
        }
    };
    for (_, own) in macros.iter().filter(|(_, own)| own.within.is_none()) {
        if is_callback(&own.name) && covers(own, action) {
            run.extend(own.args.iter().map(|name| (name.as_str(), true)));
        } else if own.name == "rescue_from" {
            let with = own.option("with").unwrap_or_default();
            run.extend(with.iter().map(|name| (name.as_str(), true)));
        } else if is_skip(&own.name) {
            skip(own, own, &mut run);
        } else {
            // `allow_unauthenticated_access only: :new` skips a callback in
            // its method, with the options of the class.
            let method = format!("self.{}", own.name);
            for (_, inner) in macros
                .iter()
                .filter(|(_, own)| own.within.as_ref() == Some(&method))
            {
                if is_skip(&inner.name) {
                    skip(inner, own, &mut run);
                } else if is_callback(&inner.name) && covers(own, action) {
                    run.extend(inner.args.iter().map(|name| (name.as_str(), true)));
                }
            }
        }
    }
    run
}

fn of_action(follow: &Follow<'_>, path: &str, action: &str, steps: &mut Steps) {
    let from = Stop::member(path, action);
    let classes = follow.classes;
    steps.add(&from, Stop::member(path, ""), true);
    // A method of a class above answers when the class has none.
    if let Some((owner, _)) = classes.method(path, action) {
        steps.add(&from, Stop::member(owner, action), true);
    }
    for (name, sure) in running(classes, path, action) {
        if let Some((owner, _)) = classes.method(path, name) {
            steps.add(&from, Stop::member(owner, name), sure);
        }
    }
}
