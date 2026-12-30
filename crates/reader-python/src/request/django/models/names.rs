//! The name of the app of a model, the class `Meta`, and the model that a
//! name of the code or a text is.

use std::collections::HashMap;

use super::super::classes::{Classes, around, class_of};
use super::{Model, Models, OUTSIDE, last, text_of};
use crate::request::code::{Bound, Code, Id, Value};
use crate::request::outline::{Bind, Ex};

/// The folder of the app of a file: the one of `models`.
fn folder(path: &str) -> &str {
    let folder = path.rsplit_once('/').map_or("", |own| own.0);
    let whole = folder.strip_suffix("/models").unwrap_or(folder);
    whole.split_once("/models/").map_or(whole, |own| own.0)
}

/// The names of the apps that an `AppConfig` gives, by their folder.
pub(super) fn labels<'r>(code: &Code<'r>, classes: &Classes) -> HashMap<&'r str, String> {
    let mut found = HashMap::new();
    for (file, outline) in code.outlines.iter().enumerate() {
        for at in 0..outline.classes.len() {
            let class = Id { file, at };
            if !classes.line(code, class).ends(&["AppConfig"]) {
                continue;
            }
            let text = |name: &str| match classes.field(code, class, name) {
                Some((Bind::Value(Some(ex), _), own)) => text_of(code, ex, around(code, own)),
                _ => None,
            };
            let label = text("label").or_else(|| text("name").map(last));
            if let Some(label) = label {
                found.insert(folder(code.paths[file]), label.to_owned());
            }
        }
    }
    found
}

pub(super) fn label_of(labels: &HashMap<&str, String>, path: &str) -> String {
    let own = folder(path);
    let mut at = own;
    loop {
        if let Some(label) = labels.get(at) {
            return label.clone();
        }
        match at.rsplit_once('/') {
            Some((above, _)) => at = above,
            None => return own.rsplit('/').next().unwrap_or_default().to_owned(),
        }
    }
}

/// The class `Meta` of a class itself.
pub(super) fn meta(code: &Code<'_>, class: Id) -> Option<Id> {
    let mut fields = code.class(class).fields.iter().rev();
    fields.find_map(|(name, bind)| match bind {
        Bind::Class(at) if name == "Meta" => Some(Id {
            file: class.file,
            at: *at,
        }),
        _ => None,
    })
}

impl<'r> Models<'r> {
    /// The model that `AUTH_USER_MODEL` of the settings names.
    pub(super) fn user_of(&self, code: &Code<'r>) -> usize {
        let named = (0..code.outlines.len()).find_map(|file| {
            let binds = &code.outlines[file].functions[0].binds;
            let mut own = binds.iter().filter(|own| own.0 == "AUTH_USER_MODEL");
            own.find_map(|(_, bind)| match bind {
                Bind::Value(Some(Ex::Text(text, _)), _) => self.by_text(text, None),
                _ => None,
            })
        });
        named.unwrap_or(self.own)
    }

    /// `"accounts.Project"`, `"Project"`, `"self"`.
    fn by_text(&self, text: &str, near: Option<usize>) -> Option<usize> {
        if text == "self" {
            return near;
        }
        let (label, name) = match text.rsplit_once('.') {
            Some((label, name)) => (Some(label), name),
            None => (None, text),
        };
        let own = self.by_name.get(name).map_or(&[][..], Vec::as_slice);
        let of = |label: &str| own.iter().copied().find(|at| self.all[*at].label == label);
        match label {
            Some(label) => of(label),
            None => near
                .and_then(|near| of(&self.all[near].label))
                .or(if own.len() == 1 { Some(own[0]) } else { None }),
        }
        .or_else(|| {
            let is =
                |own: &Model<'_>| own.name == name && label.is_none_or(|label| own.label == label);
            let outside = self.all.iter().skip(self.own).take(OUTSIDE.len());
            outside.clone().position(is).map(|at| self.own + at)
        })
    }

    /// The model that a name of a library is.
    pub(in crate::request::django) fn outside(&self, full: &str) -> Option<usize> {
        let at = OUTSIDE.iter().position(|own| own.0 == full)?;
        Some(self.own + at)
    }

    /// The model that an expression of a class names.
    pub(in crate::request::django) fn named(
        &self,
        code: &Code<'r>,
        ex: &'r Ex,
        scope: Id,
        near: Option<usize>,
    ) -> Option<usize> {
        match ex {
            Ex::Text(text, _) => return self.by_text(text, near),
            Ex::Call(call) if call.callee.last() == "get_user_model" => return Some(self.user),
            ex if ex.last() == "AUTH_USER_MODEL" => return Some(self.user),
            _ => {}
        }
        if let Some(class) = class_of(code, ex, scope, 0) {
            return self.by_class.get(&class).copied();
        }
        match code.value(ex, scope, 0)? {
            Value::Lib(full) => self.outside(&full),
            Value::Bound(Bound {
                value: Some(own),
                scope,
                each: false,
                ..
            }) if own != ex => self.named(code, own, scope, near),
            _ => None,
        }
    }
}
