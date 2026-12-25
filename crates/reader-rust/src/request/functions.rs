//! The functions on the way of an address, with their lines and with the name that a person knows (35a).

use std::collections::BTreeSet;

use ikarita_model::{FunctionLines, Place, Stop};

use super::follow::Index;
use super::stop;

/// The functions that a request reaches, and each constant and each macro
/// that holds the text of one of their queries. `queries` are the places of
/// these texts.
pub(super) fn functions(
    index: &Index<'_>,
    reached: &[bool],
    queries: &BTreeSet<Place>,
) -> BTreeSet<FunctionLines> {
    let own = index.functions.iter().enumerate();
    let own = own.filter(|(at, _)| reached[*at]);
    let mut found: BTreeSet<FunctionLines> = own
        .filter_map(|(at, source)| {
            let (first, last) = source.item.lines?;
            Some(FunctionLines {
                at: stop(index, at),
                name: known_name(index, at),
                first,
                last,
            })
        })
        .collect();
    let mut text = |file: &str, name: String, line: u32| {
        if queries.contains(&Place::line(file, line)) {
            found.insert(FunctionLines {
                at: Stop::member(file, &name),
                name,
                first: line,
                last: line,
            });
        }
    };
    for source in &index.constants {
        text(source.file, source.item.name.clone(), source.item.line);
    }
    for source in index.macros.values() {
        for (_, line) in &source.item.texts {
            text(source.file, format!("{}!", source.item.name), *line);
        }
    }
    found
}

/// `orders::list` for a function at the top of `orders.rs`: its own name is
/// often the same in many files. `Store::list` for a method.
fn known_name(index: &Index<'_>, function: usize) -> String {
    let member = index.member(function);
    let source = &index.functions[function];
    if source.item.closure || member.contains("::") {
        return member;
    }
    let mut names = source.file.rsplit('/');
    let file = names.next().unwrap_or_default().trim_end_matches(".rs");
    let module = if file == "mod" {
        names.next().unwrap_or_default()
    } else {
        file
    };
    match module {
        "" | "main" | "lib" => member,
        module => format!("{module}::{member}"),
    }
}
