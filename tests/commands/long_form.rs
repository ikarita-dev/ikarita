//! Reads the levels of a snapshot back into complete pictures (14a, "The
//! levels"), for the tests. It is written from the spec and shares no code
//! with the tool or with the reader of the page.

use serde_json::{Map, Value, json};

/// Each level with its complete pictures: the values of the first one, and
/// under `change` and `full` the ones of the other pictures, when they are
/// there.
pub fn levels(snapshot: &Value) -> Vec<Value> {
    let parts = snapshot["now"]["parts"].as_array().expect("the parts");
    let levels = snapshot["levels"].as_array().expect("the levels");
    levels.iter().map(|level| level_of(level, parts)).collect()
}

fn name(value: &Value, parts: &[Value]) -> Value {
    value.as_u64().map_or_else(
        || value.clone(),
        |at| parts[usize::try_from(at).expect("small")]["name"].clone(),
    )
}

fn level_of(level: &Value, parts: &[Value]) -> Value {
    let (mut boxes, mut lines) = (Vec::new(), Vec::new());
    let mut read = |own: &Value, first: Option<&Value>| {
        let mut all: Map<String, Value> = first.map_or_else(Map::new, |first| {
            first.as_object().expect("a picture").clone()
        });
        for (key, value) in own.as_object().expect("a picture") {
            let list = || value.as_array().expect("a list").iter();
            let value = match key.as_str() {
                "change" | "full" => continue,
                "parts" => list().map(|own| name(own, parts)).collect(),
                "boxes" => list().map(|own| box_of(own, parts, &mut boxes)).collect(),
                "lines" => list().map(|own| line_of(own, parts, &mut lines)).collect(),
                _ => value.clone(),
            };
            all.insert(key.clone(), value);
        }
        Value::Object(all)
    };
    let base = read(level, None);
    let change = level.get("change").map(|own| read(own, Some(&base)));
    let full = level.get("full").map(|own| {
        let full = read(own, Some(&base));
        let change = own.get("change").map(|own| read(own, Some(&full)));
        (full, change)
    });
    let mut made = base;
    if let Some((mut full, change)) = full {
        full["change"] = change.unwrap_or(Value::Null);
        made["full"] = full;
    }
    if let Some(change) = change {
        made["change"] = change;
    }
    made
}

fn at(value: &Value) -> usize {
    usize::try_from(value.as_u64().expect("a number")).expect("small")
}

fn box_of(own: &Value, parts: &[Value], seen: &mut Vec<Value>) -> Value {
    if own.is_u64() {
        return seen[at(own)].clone();
    }
    let made = if let Some(moved) = own.as_array() {
        let mut item = seen[at(&moved[0])].clone();
        item["x"] = moved[1].clone();
        item["y"] = moved[2].clone();
        item
    } else {
        let mut item = own.clone();
        item["part"] = name(&own["part"], parts);
        item
    };
    seen.push(made.clone());
    made
}

fn line_of(own: &Value, parts: &[Value], seen: &mut Vec<Value>) -> Value {
    if own.is_u64() {
        return seen[at(own)].clone();
    }
    let list = own.as_array().expect("a line");
    let kind = at(&list[4]);
    let route = list.get(5).map_or("", |own| own.as_str().expect("a route"));
    let mut made = json!({
        "from": name(&list[0], parts), "to": name(&list[1], parts),
        "direct": list[2], "insideCount": list[3], "exact": kind & 16 == 0,
        "quiet": kind & 4 != 0, "removed": kind & 8 != 0, "path": points(route),
    });
    if list.len() > 5 {
        let direction = ["up", "right", "down", "left"][kind & 3];
        made["arrow"] = json!({ "x": list[6], "y": list[7], "direction": direction });
    }
    made["word"] = list.get(8).cloned().unwrap_or_default();
    seen.push(made.clone());
    made
}

/// The steps of a route, each one with its letter and its points in tenths:
/// one form for the relative and the absolute steps.
pub fn points(route: &str) -> Value {
    let mut steps: Vec<Value> = Vec::new();
    let mut here = [0.0, 0.0];
    let mut rest = route;
    while let Some(letter) = rest.chars().next() {
        let end = rest[1..].find(|own: char| own.is_ascii_alphabetic());
        let end = end.map_or(rest.len(), |end| end + 1);
        let numbers = numbers(&rest[1..end]);
        rest = &rest[end..];
        let from = if letter.is_ascii_lowercase() {
            here
        } else {
            [0.0, 0.0]
        };
        let own: Vec<f64> = match letter.to_ascii_uppercase() {
            'H' => vec![from[0] + numbers[0], here[1]],
            'V' => vec![here[0], from[1] + numbers[0]],
            _ => numbers
                .iter()
                .zip(from.iter().cycle())
                .map(|(own, from)| own + from)
                .collect(),
        };
        here = [own[own.len() - 2], own[own.len() - 1]];
        let step = match letter.to_ascii_uppercase() {
            'H' | 'V' => 'L',
            other => other,
        };
        let own = own.iter().map(|own| format!("{:.1}", own + 0.0));
        steps.push(json!([
            step,
            own.map(|own| own.replace("-0.0", "0.0"))
                .collect::<Vec<_>>()
        ]));
    }
    Value::Array(steps)
}

/// The numbers of a step as the browser reads them: a `-` and a second `.`
/// start a new one.
fn numbers(text: &str) -> Vec<f64> {
    let mut all: Vec<String> = Vec::new();
    let mut is_open = false;
    for letter in text.chars() {
        if letter == ' ' || letter == ',' {
            is_open = false;
            continue;
        }
        let is_second = letter == '.' && all.last().is_some_and(|own| own.contains('.'));
        if !is_open || letter == '-' || is_second {
            all.push(String::new());
        }
        is_open = true;
        all.last_mut().expect("a number").push(letter);
    }
    all.iter()
        .map(|own| own.parse().expect("a number"))
        .collect()
}
