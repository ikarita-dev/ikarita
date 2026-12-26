//! What `super` runs (33h): the method with the same name in a module of
//! the class, in a class above, or in a class above one with the module.

use ikarita_model::Stop;

use super::super::classes::Classes;
use super::{Follow, Form, Here, Out, Value};
use crate::parse::Member;

/// The methods that `super` can run from a file, each with its file.
fn above<'f>(
    classes: &Classes<'f>,
    path: &str,
    name: &str,
    depth: usize,
) -> (Vec<(&'f str, &'f Member)>, bool) {
    if let Some(own) = classes.after(path, path, name) {
        return (vec![own], true);
    }
    let mut found: Vec<(&'f str, &'f Member)> = Vec::new();
    let mut sure = true;
    if depth > 8 {
        return (found, false);
    }
    // A module: what is after it in each class that has it.
    for user in classes.users(path) {
        let next = match classes.after(user, path, name) {
            Some(own) => (vec![own], true),
            None => above(classes, user, name, depth + 1),
        };
        // One class with nothing above: the module does not always run it.
        sure &= next.1 && !next.0.is_empty();
        for own in next.0 {
            if found.iter().all(|(path, _)| *path != own.0) {
                found.push(own);
            }
        }
    }
    sure &= found.len() == 1;
    (found, sure)
}

impl<'f> Follow<'f> {
    /// The steps of `super`, and the value that it gives.
    pub(super) fn above(&self, here: &Here<'_>, out: Out<'_>) -> Option<Value<'f>> {
        let name = &here.member.name;
        if name.is_empty() || here.view {
            return None;
        }
        let (found, sure) = above(self.classes, here.path, name, 0);
        for (path, _) in &found {
            out(Stop::member(path, name), sure);
        }
        let (owner, member) = *found.first()?;
        let this = self.this(here)?;
        let form = if name.starts_with("self.") {
            Form::Class
        } else {
            Form::One
        };
        let value = self.result(Value { form, ..this }, owner, member)?;
        Some(Value {
            sure: value.sure && sure,
            ..value
        })
    }
}
