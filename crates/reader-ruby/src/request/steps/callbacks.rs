//! The callbacks of the controllers (33h): the methods that run around each
//! action, with `only:`, `except:` and the skips, and the handlers of errors.

use std::collections::BTreeSet;

use ikarita_model::Stop;

use super::super::Answer;
use super::Steps;
use super::classes::Classes;
use super::follow::Follow;
use crate::parse::Macro;

/// The most methods of a class that call each other.
const DEPTH: usize = 5;

/// The kind of a callback, or of the skip of one: `before_action`.
fn kind(name: &str) -> Option<&str> {
    let ends = ["prepend_", "append_", "skip_"];
    let kind = ends.iter().find_map(|start| name.strip_prefix(start));
    let kind = kind.unwrap_or(name);
    matches!(kind, "before_action" | "after_action" | "around_action").then_some(kind)
}

/// The actions of `only:` or `except:`.
#[derive(Clone, Copy, Default)]
enum Named<'m> {
    /// The call has no such option.
    #[default]
    All,
    These(&'m [String]),
    /// The code has a list that the map does not know.
    Unknown,
}

/// The options that a call gives to a method of the class.
#[derive(Clone, Copy, Default)]
struct Given<'m> {
    only: Named<'m>,
    except: Named<'m>,
    conditional: bool,
}

impl<'m> Given<'m> {
    /// The options of a call; the ones around it count when the method
    /// passes them on (`**options`, `only: only`).
    fn of(own: &'m Macro, around: Given<'m>, is_inner: bool) -> Self {
        let passes = own.option("**").is_some();
        let named = |key: &str, around: Named<'m>| match own.option(key) {
            Some([]) if is_inner => around,
            Some([]) => Named::Unknown,
            Some(names) => Named::These(names),
            None if passes => around,
            None => Named::All,
        };
        let is_conditional = own.option("if").is_some() || own.option("unless").is_some();
        Given {
            only: named("only", around.only),
            except: named("except", around.except),
            conditional: is_conditional || (passes && around.conditional),
        }
    }

    /// Whether the options have an action; none when the map cannot say it.
    fn covers(self, action: &str) -> Option<bool> {
        let has = |names: Named<'_>| match names {
            Named::All => None,
            Named::These(names) => Some(Some(names.iter().any(|name| name == action))),
            Named::Unknown => Some(None),
        };
        match (has(self.only).unwrap_or(Some(true)), has(self.except)) {
            (Some(false), _) | (_, Some(Some(true))) => Some(false),
            (None, _) | (_, Some(None)) => None,
            _ => Some(true),
        }
    }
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

/// One callback of an action, with `false` when a condition can skip it.
struct Runs<'f> {
    kind: &'f str,
    name: &'f str,
    sure: bool,
}

/// The callbacks that run around an action, each with `false` when the code
/// does not prove it.
pub(super) fn running<'f>(classes: &Classes<'f>, path: &str, action: &str) -> Vec<(&'f str, bool)> {
    let mut run = Vec::new();
    for (_, own) in classes.macros(path) {
        // A module of the older form adds its callbacks when a class takes
        // it in.
        if own.within.is_none() || own.within.as_deref() == Some("self.included") {
            let given = Given::of(own, Given::default(), false);
            step(classes, path, action, (own, given), &mut run, 0);
        }
    }
    run.into_iter().map(|own| (own.name, own.sure)).collect()
}

/// What one call in a class does to the callbacks, in the order of the code.
fn step<'f>(
    classes: &Classes<'f>,
    path: &str,
    action: &str,
    (own, given): (&'f Macro, Given<'f>),
    run: &mut Vec<Runs<'f>>,
    depth: usize,
) {
    if own.name == "rescue_from" {
        let with = own.option("with").unwrap_or_default();
        run.extend(with.iter().map(|name| Runs {
            kind: "rescue_from",
            name,
            sure: true,
        }));
        return;
    }
    let covers = given.covers(action);
    let Some(kind) = kind(&own.name) else {
        // `allow_unauthenticated_access only: :new` skips a callback in its
        // method, with the options of the class.
        let method = format!("self.{}", own.name);
        if depth < DEPTH
            && let Some((owner, _)) = classes.method(path, &method)
            && let Some(class) = classes.get(owner)
        {
            for inner in &class.file.inside.macros {
                if inner.within.as_ref() == Some(&method) {
                    let given = Given::of(inner, given, true);
                    step(classes, path, action, (inner, given), run, depth + 1);
                }
            }
        }
        return;
    };
    for name in &own.args {
        let is_own = |own: &Runs<'_>| own.kind == kind && own.name == name;
        if own.name.starts_with("skip_") {
            match covers {
                Some(false) => {}
                Some(true) if !given.conditional => run.retain(|own| !is_own(own)),
                // The skip does not always apply.
                _ => run
                    .iter_mut()
                    .filter(|own| is_own(own))
                    .for_each(|own| own.sure = false),
            }
            continue;
        }
        // Rails keeps only the last callback with a name.
        run.retain(|own| !is_own(own));
        if covers != Some(false) {
            let own = Runs {
                kind,
                name,
                sure: covers.is_some(),
            };
            run.push(own);
        }
    }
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
