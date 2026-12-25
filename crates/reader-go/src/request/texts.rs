//! The fixed texts of the code: a string, a constant, a sum, `Sprintf` and
//! `path.Join`, with a hole for each part that only the running program
//! knows.

use std::rc::Rc;

use ikarita_model::HOLE;

use super::index::Item;
use super::outline::{At, Call, Step};
use super::values::{Value, Values};

/// The deepest text that the reader follows.
const DEEPEST: usize = 24;

/// The longest text that the reader makes from parts.
const LONGEST: usize = 1 << 20;

impl Values<'_, '_> {
    /// The text of a step, with its holes.
    pub(super) fn text(&self, function: usize, at: At) -> String {
        self.deep_text(function, at, 0)
            .map_or_else(|| HOLE.to_string(), |text| text.to_string())
    }

    /// The variable or the constant of a package that a step names.
    pub(super) fn global(&self, function: usize, at: At) -> Option<(usize, At)> {
        let index = self.index;
        let own = index.functions[function].file;
        let item = match index.step(function, at)? {
            Step::Name(name) => index.item(index.files[own].package, name)?,
            Step::Select(on, name) => match self.value(function, *on) {
                Value::Package(package) => index.item(package, name)?,
                _ => return None,
            },
            _ => return None,
        };
        match item {
            Item::Global(function, at) => Some((function, at)),
            _ => None,
        }
    }

    fn deep_text(&self, function: usize, at: At, depth: usize) -> Option<Rc<str>> {
        if depth > DEEPEST {
            return None;
        }
        let key = (function, at);
        if let Some(own) = self.texts.borrow().get(&key) {
            return own.clone();
        }
        // A text that needs itself is not known.
        self.texts.borrow_mut().insert(key, None);
        let own = self.read_text(function, at, depth);
        let own = own.filter(|text| text.len() <= LONGEST).map(Rc::from);
        self.texts.borrow_mut().insert(key, own.clone());
        own
    }

    fn read_text(&self, function: usize, at: At, depth: usize) -> Option<String> {
        let deep = |at: At| Some(self.deep_text(function, at, depth + 1)?.to_string());
        match self.index.step(function, at)? {
            Step::Text(text, _) => Some(text.clone()),
            Step::Sum(parts, _) => {
                let part =
                    |part: &Option<At>| part.and_then(deep).unwrap_or_else(|| HOLE.to_string());
                Some(tidy(parts.iter().map(part).collect()))
            }
            // The type of a constant is its first value.
            Step::Variable(values) => {
                let is_value =
                    |own: &&At| !matches!(self.index.step(function, **own), Some(Step::Typed(_)));
                match values.iter().filter(is_value).collect::<Vec<_>>()[..] {
                    [one] => deep(*one),
                    _ => None,
                }
            }
            Step::Name(_) | Step::Select(..) => {
                // `http.MethodGet`.
                if let Value::LibItem(path, name) = self.value(function, at) {
                    let word = name.strip_prefix("Method")?;
                    return (&*path == "net/http").then(|| word.to_uppercase());
                }
                let (function, at) = self.global(function, at)?;
                Some(self.deep_text(function, at, depth + 1)?.to_string())
            }
            Step::Call(call) => self.call_text(function, call, depth),
            _ => None,
        }
    }

    fn call_text(&self, function: usize, call: &Call, depth: usize) -> Option<String> {
        let arg = |at: usize| {
            let at = call.args.get(at).copied().flatten()?;
            Some(self.deep_text(function, at, depth + 1)?.to_string())
        };
        if let Some(Step::Name(name)) = self.index.step(function, call.callee)
            && name == "string"
        {
            return arg(0);
        }
        match self.value(function, call.callee) {
            Value::LibItem(path, name) => match (&*path, &*name) {
                ("fmt", "Sprintf") => {
                    let more = (1..call.args.len()).map(arg).collect::<Vec<_>>();
                    Some(tidy(filled(&arg(0)?, &more)))
                }
                ("path" | "path/filepath", "Join") => {
                    let parts = (0..call.args.len()).map(arg);
                    let parts = parts.map(|own| own.unwrap_or_else(|| HOLE.to_string()));
                    Some(joined(&parts.collect::<Vec<_>>()))
                }
                (
                    "strings",
                    "TrimSuffix" | "TrimPrefix" | "TrimSpace" | "TrimRight" | "TrimLeft",
                ) => arg(0),
                _ => None,
            },
            Value::TypeName(_) => arg(0),
            // A function that only gives a text: `func Prefix() string`.
            Value::Function(own) => {
                let item = self.index.functions[own].item;
                match item.gives.as_slice() {
                    [one] if item.parameters.is_empty() => {
                        Some(self.deep_text(own, *one, depth + 1)?.to_string())
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

/// True when the text has no hole.
pub(super) fn is_fixed(text: &str) -> bool {
    !text.contains(HOLE)
}

/// One hole for more than one side by side.
fn tidy(text: String) -> String {
    let two = format!("{HOLE}{HOLE}");
    let mut text = text;
    while text.contains(&two) {
        text = text.replace(&two, &HOLE.to_string());
    }
    text
}

/// `path.Join`: one `/` between the parts, and none at the end.
fn joined(parts: &[String]) -> String {
    let root = parts
        .iter()
        .find(|own| !own.is_empty())
        .is_some_and(|own| own.starts_with('/'));
    let parts = parts.iter().flat_map(|own| own.split('/'));
    let parts: Vec<&str> = parts.filter(|own| !own.is_empty() && *own != ".").collect();
    format!("{}{}", if root { "/" } else { "" }, parts.join("/"))
}

/// The format of `Sprintf` with its values.
fn filled(format: &str, values: &[Option<String>]) -> String {
    let mut found = String::new();
    let mut values = values.iter();
    let mut rest = format;
    while let Some((before, after)) = rest.split_once('%') {
        found.push_str(before);
        if let Some(after) = after.strip_prefix('%') {
            found.push('%');
            rest = after;
            continue;
        }
        let end = after.find(|c: char| c.is_ascii_alphabetic());
        let Some(end) = end else {
            rest = "";
            break;
        };
        match values.next() {
            Some(Some(text)) => found.push_str(text),
            _ => found.push(HOLE),
        }
        rest = &after[end + 1..];
    }
    found.push_str(rest);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_format_takes_its_values_and_a_hole_for_each_other_one() {
        let values = [Some("books".to_owned()), None];
        assert_eq!(
            filled("SELECT * FROM %s WHERE id = %-3d AND a LIKE '%%'", &values),
            format!("SELECT * FROM books WHERE id = {HOLE} AND a LIKE '%'")
        );
    }

    #[test]
    fn the_parts_of_a_path_have_one_sign_between_them() {
        let parts = ["/api/", "", "/v1", "books/"].map(str::to_owned);
        assert_eq!(joined(&parts), "/api/v1/books");
        assert_eq!(tidy(format!("/{HOLE}{HOLE}{HOLE}/a")), format!("/{HOLE}/a"));
    }
}
