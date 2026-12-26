//! The names of the components of Livewire: the ones that the code registers, and the class and the view of a name (33b).

use std::collections::BTreeMap;

use ikarita_model::ReaderError;

use super::{CLASSES, Registered, uses};
use crate::child::PhpFiles;
use crate::parse::{Base, Value};
use crate::paths::file_name;
use crate::run::Run;

/// `Livewire::component('name', X::class)` of the providers of each App.
///
/// # Errors
///
/// `ReadFailed` when a provider cannot be read.
pub(crate) fn registered(
    run: &Run,
    kept: &[Vec<&str>],
    files: &mut PhpFiles,
) -> Result<Registered, ReaderError> {
    let mut all = Vec::with_capacity(kept.len());
    for (at, mine) in kept.iter().enumerate() {
        let mut names = BTreeMap::new();
        if uses(run, at) {
            let is_provider = |path: &&&str| file_name(path).ends_with("ServiceProvider.php");
            for path in mine.iter().filter(is_provider) {
                if let Some(script) = files.script(&(*path).to_owned())? {
                    let bodies = script.methods.iter().map(|(_, body)| body);
                    bodies.for_each(|body| of_calls(body, &mut names));
                }
            }
        }
        all.push(names);
    }
    Ok(all)
}

fn of_calls(body: &[Value], names: &mut BTreeMap<String, String>) {
    for value in body {
        match value {
            Value::Closure(inner) => of_calls(inner, names),
            Value::Chain(chain) => {
                let is_livewire = matches!(&chain.base, Base::Class(class)
                    if class.rsplit('\\').next() == Some("Livewire"));
                for link in &chain.links {
                    if is_livewire
                        && link.is("component")
                        && let Some(name) = link.arg(0, "name").and_then(Value::text)
                        && let Some(Value::Class(class)) = link.arg(1, "class")
                    {
                        names.insert(name.to_owned(), class.clone());
                    }
                    for arg in &link.args {
                        if let Value::Closure(inner) = &arg.value {
                            of_calls(inner, names);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// The classes of a name: `orders.table-row` is `Orders\TableRow`, and
/// `orders` can be `Orders\Index` too.
pub(super) fn class_names(name: &str) -> Vec<String> {
    let studly = |piece: &str| -> String {
        let words = piece.split(['-', '_']);
        let word = |word: &str| {
            let mut letters = word.chars();
            let first = letters.next().map(|first| first.to_ascii_uppercase());
            first.into_iter().chain(letters).collect::<String>()
        };
        words.map(word).collect()
    };
    let pieces: Vec<String> = name.split('.').map(studly).collect();
    let is_name = |piece: &String| {
        !piece.is_empty() && piece.chars().all(|letter| letter.is_ascii_alphanumeric())
    };
    if !pieces.iter().all(is_name) {
        return Vec::new();
    }
    let class = pieces.join("\\");
    let last = pieces.last().map_or("", String::as_str);
    let ends = [String::new(), "\\Index".to_owned(), format!("\\{last}")];
    let spaces = CLASSES.iter();
    spaces
        .flat_map(|(_, space)| ends.iter().map(move |end| (space, end)))
        .map(|(space, end)| format!("{space}\\{class}{end}"))
        .collect()
}

/// `Orders/TableRow` is `orders/table-row`.
pub(super) fn kebab(class: &str) -> String {
    let mut name = String::with_capacity(class.len() + 4);
    for letter in class.chars() {
        if letter.is_ascii_uppercase() && !name.is_empty() && !name.ends_with('/') {
            name.push('-');
        }
        name.push(letter.to_ascii_lowercase());
    }
    name
}
