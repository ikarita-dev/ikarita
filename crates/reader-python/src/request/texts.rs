//! The fixed texts of the code (33k): each text that an expression can give,
//! with a hole for each part that only the running program knows.

use std::rc::Rc;

use ikarita_model::HOLE;

use super::code::{Bound, Code, Id, Value};
use super::outline::{Call, Ex};

/// The deepest value that the reader follows for a text.
const DEEPEST: usize = 10;

/// The most texts of one expression: more of them are one hole.
const MOST: usize = 32;

/// The longest text.
const LONGEST: usize = 1 << 18;

fn hole() -> Vec<String> {
    vec![HOLE.to_string()]
}

impl<'r> Code<'r> {
    pub(super) fn texts(&self, ex: &'r Ex, scope: Id) -> Vec<String> {
        self.texts_in(ex, scope, 0)
    }

    /// Reads an expression one time for each depth: functions can give what
    /// the others give, and the ways between them double at each step.
    fn texts_in(&self, ex: &'r Ex, scope: Id, depth: usize) -> Vec<String> {
        if depth > DEEPEST {
            return hole();
        }
        if let Ex::Text(text, _) = ex {
            return vec![text.clone()];
        }
        let key = (std::ptr::from_ref(ex) as usize, scope, depth);
        if let Some(known) = self.texts.borrow().get(&key) {
            return known.to_vec();
        }
        let found = self.read_texts(ex, scope, depth);
        let mut texts = self.texts.borrow_mut();
        texts.insert(key, Rc::new(found.clone()));
        found
    }

    fn read_texts(&self, ex: &'r Ex, scope: Id, depth: usize) -> Vec<String> {
        let deep = depth + 1;
        match ex {
            Ex::Text(text, _) => vec![text.clone()],
            Ex::Sum(parts, _) => {
                let mut all = vec![String::new()];
                for part in parts {
                    let part = self.texts_in(part, scope, deep);
                    all = joined(&all, &part);
                }
                all
            }
            Ex::Either(all) => {
                let all = all.iter().flat_map(|own| self.texts_in(own, scope, deep));
                few(all.collect())
            }
            Ex::Name(name) => self.of_values(&self.all_of(name, scope), deep),
            Ex::Field(..) => {
                let own = self.value(ex, scope, 0);
                self.of_values(&own.into_iter().collect::<Vec<_>>(), deep)
            }
            Ex::Call(call) => self.of_call(call, scope, deep),
            // `TABLES[kind]`: each text of the dictionary.
            Ex::Index(..) => self.of_items(ex, scope),
            Ex::Hole | Ex::List(_) | Ex::Many(_) => hole(),
        }
    }

    fn of_values(&self, all: &[Value<'r>], depth: usize) -> Vec<String> {
        let mut found = Vec::new();
        for own in all {
            match own {
                // `sql: str` says no value.
                Value::Bound(Bound { value: None, .. }) => {}
                Value::Bound(Bound {
                    value: Some(ex),
                    scope,
                    each: false,
                    ..
                }) => found.extend(self.texts_in(ex, *scope, depth)),
                Value::Bound(Bound {
                    value: Some(ex),
                    scope,
                    each: true,
                    ..
                }) => found.extend(self.of_list(ex, *scope)),
                _ => found.extend(hole()),
            }
        }
        few(found)
    }

    /// The texts of `for x in list`, when each item is a text.
    fn of_list(&self, ex: &'r Ex, scope: Id) -> Vec<String> {
        let mut found = Vec::new();
        for (own, _) in self.items(ex, scope).iter() {
            match own {
                Ex::List(all) => found.extend(all.iter()),
                _ => return hole(),
            }
        }
        fixed(&found)
    }

    /// The texts of an item of a list or of a dictionary.
    fn of_items(&self, ex: &'r Ex, scope: Id) -> Vec<String> {
        let all = self.items(ex, scope);
        fixed(&all.iter().map(|own| own.0).collect::<Vec<_>>())
    }

    fn of_call(&self, call: &'r Call, scope: Id, depth: usize) -> Vec<String> {
        if let Ex::Field(on, name) = &call.callee {
            match name.as_str() {
                "format" => {
                    let all = self.texts_in(on, scope, depth).into_iter();
                    return few(all.map(|text| formatted(&text)).collect());
                }
                "strip" | "lstrip" | "rstrip" => return self.texts_in(on, scope, depth),
                "dedent" => {
                    let own = call.args.first();
                    return own.map_or_else(hole, |own| self.texts_in(own, scope, depth));
                }
                _ => {}
            }
        }
        // A function of the app that gives a text.
        let Some(Value::Function(id)) = self.value(&call.callee, scope, 0) else {
            return hole();
        };
        let gives = &self.function(id).gives;
        if gives.is_empty() {
            return hole();
        }
        let all = gives.iter().flat_map(|ex| self.texts_in(ex, id, depth));
        few(all.collect())
    }
}

/// The texts of these expressions; a hole when one of them is no text.
fn fixed(all: &[&Ex]) -> Vec<String> {
    let texts = all.iter().map(|own| match own {
        Ex::Text(text, _) => Some(text.clone()),
        _ => None,
    });
    texts.collect::<Option<Vec<_>>>().map_or_else(hole, few)
}

/// Each text of the first list with each one of the second list after it.
fn joined(all: &[String], next: &[String]) -> Vec<String> {
    if all.len() * next.len() > MOST {
        return all.iter().map(|own| format!("{own}{HOLE}")).collect();
    }
    let all = all.iter().flat_map(|start| {
        next.iter().map(move |end| {
            // Two holes side by side are one.
            let end = match start.ends_with(HOLE) {
                true => end.trim_start_matches(HOLE),
                false => end,
            };
            format!("{start}{end}")
        })
    });
    few(all.collect())
}

/// Each text one time; a hole for too many of them.
fn few(all: Vec<String>) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for own in all {
        if own.len() > LONGEST || found.len() > MOST {
            return hole();
        }
        if !found.contains(&own) {
            found.push(own);
        }
    }
    if found.is_empty() { hole() } else { found }
}

/// `"FROM {}".format(table)`: a hole for each value.
fn formatted(text: &str) -> String {
    let mut found = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}']) {
        found.push_str(&rest[..at]);
        let own = &rest[at..];
        if own.starts_with("{{") || own.starts_with("}}") {
            found.push_str(&own[..1]);
            rest = &own[2..];
            continue;
        }
        found.push(HOLE);
        rest = own.find('}').map_or("", |end| &own[end + 1..]);
    }
    found.push_str(rest);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_format_has_a_hole_for_each_value() {
        assert_eq!(
            formatted("SELECT '{{}}' FROM {} WHERE {name:>3}"),
            format!("SELECT '{{}}' FROM {HOLE} WHERE {HOLE}")
        );
    }

    #[test]
    fn too_many_texts_are_a_hole() {
        let all: Vec<String> = (0..8).map(|own| own.to_string()).collect();
        let two = joined(&all, &["a".to_owned(), "b".to_owned()]);
        assert_eq!(two.len(), 16);
        assert_eq!(joined(&two, &all)[0], format!("0a{HOLE}"));
        assert_eq!(few(vec!["a".to_owned(), "a".to_owned()]), ["a"]);
        assert_eq!(few(Vec::new()), [HOLE.to_string()]);
    }
}
