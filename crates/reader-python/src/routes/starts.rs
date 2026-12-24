use std::collections::BTreeSet;

use crate::look::Look;
use crate::parse::Expr;
use crate::paths::{file_name, folder_of, in_folder};
use crate::resolve::Spot;

/// The files of routes that the settings of an App name (32f).
pub(super) fn starts(look: &Look<'_>, kept: &[&str]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for path in kept {
        let settings = look.file(path).map_or(&[][..], |file| &file.settings);
        let named = settings.iter().filter(|s| s.name == "ROOT_URLCONF");
        for (name, _) in named.flat_map(|setting| &setting.texts) {
            if let Some(Spot { path, name: None }) = look.absolute(path, name) {
                found.insert(path);
            }
        }
    }
    if found.is_empty() {
        for path in kept {
            if matches!(file_name(path), "settings.py" | "wsgi.py" | "asgi.py") {
                let urls = in_folder(folder_of(path), "urls.py");
                found.extend(kept.contains(&urls.as_str()).then_some(urls));
            }
        }
    }
    found
}

/// The files that the lists of a file include.
pub(super) fn included(look: &Look<'_>, path: &str) -> Vec<String> {
    let mut found = Vec::new();
    let sets = look.file(path).map_or(&[][..], |file| &file.web.sets);
    let mut todo: Vec<&Expr> = sets.iter().map(|set| &set.value).collect();
    while let Some(expr) = todo.pop() {
        match expr {
            Expr::List(items) | Expr::Join(items) | Expr::Either(items) => todo.extend(items),
            Expr::Star(inner) => todo.push(inner),
            Expr::Call(call) => {
                let target = match call.args.first() {
                    Some(Expr::Text(name)) => look.absolute(path, name),
                    Some(Expr::Name(name)) => look.find(path, name),
                    _ => None,
                };
                if call.last() == "include"
                    && let Some(Spot { path, name: None }) = target
                {
                    found.push(path);
                }
                todo.extend(&call.args);
            }
            _ => {}
        }
    }
    found
}
