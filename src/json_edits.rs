//! The edits that make one JSON value from another one. A local page holds
//! them for its button `Share` (14a, "The key `leaving`"): so the button
//! sends the same map as the command `share`, and no rule is written twice.

use std::collections::HashMap;

use serde_json::{Value, json};

/// The edits, in the order in which they apply. Each one is a list that
/// starts with the path (keys and positions):
///
/// - `[path, value]` sets a value;
/// - `[path]` takes a key out of an object;
/// - `[path, position, count, [values]]` puts values in the place of
///   `count` items of the list at the path.
#[must_use]
pub fn edits(from: &Value, to: &Value) -> Vec<Value> {
    let mut all = Vec::new();
    compare(from, to, &mut Vec::new(), &mut all);
    all
}

/// The length of the text of some values.
fn length(values: &[Value]) -> usize {
    values.iter().map(|value| value.to_string().len()).sum()
}

/// The new value in the place of its edits, when it is the shorter one: a
/// part that goes moves the number of each part after it.
fn compare(from: &Value, to: &Value, path: &mut Vec<Value>, all: &mut Vec<Value>) {
    let start = all.len();
    walk(from, to, path, all);
    if all.len() - start > 1 && !path.is_empty() {
        let whole = json!([path, to]);
        if length(std::slice::from_ref(&whole)) < length(&all[start..]) {
            all.truncate(start);
            all.push(whole);
        }
    }
}

fn walk(from: &Value, to: &Value, path: &mut Vec<Value>, all: &mut Vec<Value>) {
    match (from, to) {
        _ if from == to => {}
        (Value::Object(old), Value::Object(new)) => {
            for (key, value) in old {
                path.push(json!(key));
                match new.get(key) {
                    Some(other) => compare(value, other, path, all),
                    None => all.push(json!([path])),
                }
                path.pop();
            }
            for (key, value) in new.iter().filter(|(key, _)| !old.contains_key(*key)) {
                path.push(json!(key));
                all.push(json!([path, value]));
                path.pop();
            }
        }
        (Value::Array(old), Value::Array(new)) => lists(old, new, path, all),
        _ => all.push(json!([path, to])),
    }
}

/// Walks two lists side by side. The list before `at` is already right.
fn lists(old: &[Value], new: &[Value], path: &mut Vec<Value>, all: &mut Vec<Value>) {
    let same_length = old.len() == new.len();
    let mut places: HashMap<String, Vec<usize>> = HashMap::new();
    if !same_length {
        for (at, value) in old.iter().enumerate().rev() {
            places.entry(value.to_string()).or_default().push(at);
        }
    }
    let mut next = 0;
    for (at, value) in new.iter().enumerate() {
        if old.get(next) == Some(value) {
            next += 1;
            continue;
        }
        // The same item later in the old list: the items before it go.
        let later = places.get_mut(&value.to_string()).and_then(|found| {
            while found.last().is_some_and(|place| *place < next) {
                found.pop();
            }
            found.last().copied()
        });
        if let Some(later) = later {
            all.push(json!([path, at, later - next, []]));
            next = later + 1;
        } else if next < old.len() && old.len() - next >= new.len() - at {
            path.push(json!(at));
            compare(&old[next], value, path, all);
            path.pop();
            next += 1;
        } else {
            all.push(json!([path, at, 0, [value]]));
        }
    }
    if next < old.len() {
        all.push(json!([path, new.len(), old.len() - next, []]));
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::edits;

    /// Applies the edits as the page does (`sendshare.js`).
    fn apply(mut value: Value, edits: &[Value]) -> Value {
        for edit in edits {
            let edit = edit.as_array().expect("a list");
            let path = edit[0].as_array().expect("a path");
            let step = |at: &Value| match at {
                Value::String(key) => format!("/{}", key.replace('~', "~0").replace('/', "~1")),
                other => format!("/{other}"),
            };
            let pointer = |path: &[Value]| path.iter().map(step).collect::<String>();
            if let [_, at, count, items] = edit.as_slice() {
                let list = value.pointer_mut(&pointer(path)).expect("the list");
                let at = usize::try_from(at.as_u64().expect("a position")).expect("small");
                let count = usize::try_from(count.as_u64().expect("a count")).expect("small");
                let items = items.as_array().expect("values").clone();
                let list = list.as_array_mut().expect("a list");
                list.splice(at..at + count, items);
                continue;
            }
            let (last, up) = path.split_last().expect("no edit of the root");
            let holder = value.pointer_mut(&pointer(up)).expect("the holder");
            match (last, edit.get(1)) {
                (Value::String(key), Some(new)) => holder[key.as_str()] = new.clone(),
                (Value::String(key), None) => {
                    holder.as_object_mut().expect("an object").remove(key);
                }
                (at, new) => {
                    let at = usize::try_from(at.as_u64().expect("a position")).expect("small");
                    holder[at] = new.expect("a value").clone();
                }
            }
        }
        value
    }

    #[test]
    fn the_edits_make_the_other_value() {
        let cases = [
            (json!({"a": 1}), json!({"a": 1})),
            (json!({"a": 1, "b": 2}), json!({"b": 3, "c": [1]})),
            (json!({"l": [1, 2, 3, 4, 5]}), json!({"l": [2, 4]})),
            (json!({"l": [2, 4]}), json!({"l": [1, 2, 3, 4, 5]})),
            (json!({"l": [1, 1, 2, 1]}), json!({"l": [1, 2, 1, 1, 1]})),
            (
                json!({"l": [{"n": "a", "v": 1}, {"n": "b"}, {"n": "c", "v": [7, 8]}]}),
                json!({"l": [{"n": "a", "v": 2}, {"n": "c", "v": [8]}]}),
            ),
            (json!({"l": [1, 2, 3]}), json!({"l": []})),
            (json!({"l": [1, 2, 3, 4]}), json!({"l": [2, 3, 4, 5]})),
            (json!({"l": [[1, "x"], [2]]}), json!({"l": [[1], [2], [3]]})),
            (json!({"l": null}), json!({"l": {"k/~": [1]}})),
            (json!({"l": {"k/~": [1]}}), json!({"l": {"k/~": [2, 1]}})),
        ];
        for (from, to) in cases {
            assert_eq!(apply(from.clone(), &edits(&from, &to)), to, "{from}");
        }
    }

    #[test]
    fn a_removed_item_is_one_small_edit() {
        let item = |at: usize| json!({"name": format!("part {at}"), "text": "long ".repeat(9)});
        let from = json!({"l": (0..50).map(item).collect::<Vec<_>>()});
        let kept = (0..50).filter(|at| at % 20 != 7).map(item);
        let to = json!({"l": kept.collect::<Vec<_>>()});
        let made = edits(&from, &to);
        assert_eq!(made.len(), 3);
        assert_eq!(apply(from, &made), to);
    }
}
