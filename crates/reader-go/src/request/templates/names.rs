//! The names of the templates that a call gives to `html/template`, Gin and
//! Echo.

use std::collections::HashSet;

use crate::request::index::Ty;
use crate::request::outline::{At, Call, Step};
use crate::request::texts::is_fixed;
use crate::request::values::{Value, Values};
use crate::request::words::{HTML, Routes};

pub(super) fn is_html(ty: &Ty) -> bool {
    matches!(ty, Ty::Lib(path, name) if &**path == HTML && &**name == "Template")
}

/// True for a call that shows a template that a value holds.
pub(super) fn executes(value: &Value) -> bool {
    matches!(value, Value::LibMethod(ty, name) if is_html(ty)
        && matches!(&**name, "Execute" | "ExecuteTemplate"))
}

/// The arguments of a call of a library that name a template.
pub(super) fn library_names(
    values: &Values<'_, '_>,
    function: usize,
    call: &Call,
    value: &Value,
) -> Vec<At> {
    let arg = |at: usize| call.args.get(at).copied().flatten().into_iter().collect();
    let is_text = |at: &At| values.ty(function, *at).is_none();
    let texts = || {
        call.args
            .iter()
            .flatten()
            .copied()
            .filter(is_text)
            .collect()
    };
    match value {
        Value::LibMethod(ty, name) if is_html(ty) => match &**name {
            "ExecuteTemplate" => arg(1),
            "Lookup" => arg(0),
            "ParseFiles" | "ParseFS" => texts(),
            _ => Vec::new(),
        },
        Value::LibItem(path, name) if &**path == HTML => match &**name {
            "ParseFiles" | "ParseFS" => texts(),
            _ => Vec::new(),
        },
        Value::LibMethod(Ty::Lib(path, ty), name) => match (Routes::of(path), &**ty, &**name) {
            (Some(Routes::Gin | Routes::Echo), "Context", "HTML" | "Render") => arg(1),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// The parameters of the function that a text is made of.
pub(super) fn parameters(values: &Values<'_, '_>, function: usize, at: At) -> Vec<u32> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let mut front = vec![at];
    while let Some(at) = front.pop() {
        if !seen.insert(at) {
            continue;
        }
        match values.index.step(function, at) {
            Some(Step::Parameter(None, number, _)) => found.push(*number),
            Some(Step::Variable(own)) => front.extend(own),
            Some(Step::Sum(own, _)) => front.extend(own.iter().flatten()),
            Some(Step::Make(_, own)) => front.extend(own.iter().map(|own| own.1)),
            Some(Step::Element(own, _)) => front.push(*own),
            Some(Step::Call(call)) => {
                // `path.Join(folder, name)`, and `append(files, name)`.
                let passes = match values.value(function, call.callee) {
                    Value::LibItem(path, _) => {
                        matches!(&*path, "fmt" | "path" | "path/filepath" | "strings")
                    }
                    own => own == Value::Unknown,
                };
                if passes {
                    front.extend(call.args.iter().flatten());
                }
            }
            _ => {}
        }
    }
    found
}

/// The names of the templates that a value of `html/template` holds.
pub(super) fn sources(
    values: &Values<'_, '_>,
    function: usize,
    at: At,
    seen: &mut HashSet<(usize, At)>,
    names: &mut Vec<String>,
) {
    if !seen.insert((function, at)) {
        return;
    }
    let mut fixed = |at: At| {
        let text = values.text(function, at);
        if is_fixed(&text) {
            names.push(text);
        }
    };
    match values.index.step(function, at) {
        Some(Step::Variable(own)) => {
            for own in own {
                sources(values, function, *own, seen, names);
            }
        }
        Some(Step::Element(list, index)) => {
            if let Some(index) = index {
                fixed(*index);
            }
            sources(values, function, *list, seen, names);
        }
        Some(Step::Call(call)) => {
            let value = values.value(function, call.callee);
            for own in library_names(values, function, call, &value) {
                fixed(own);
            }
            match value {
                // The steps before `ParseFiles`, and the inside of `Must`.
                Value::LibMethod(ref ty, _) if is_html(ty) => {
                    if let Some(Step::Select(on, _)) = values.index.step(function, call.callee) {
                        sources(values, function, *on, seen, names);
                    }
                }
                Value::LibItem(ref path, ref name) if &**path == HTML && &**name == "Must" => {
                    if let Some(own) = call.args.first().copied().flatten() {
                        sources(values, function, own, seen, names);
                    }
                }
                Value::Function(own) => {
                    for at in &values.index.functions[own].item.gives {
                        sources(values, own, *at, seen, names);
                    }
                }
                _ => {}
            }
        }
        Some(Step::Name(_) | Step::Select(..)) => {
            if let Some((function, at)) = values.global(function, at) {
                sources(values, function, at, seen, names);
            }
        }
        _ => {}
    }
}
