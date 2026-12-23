use std::collections::BTreeMap;

use crate::cake::delimited;
use crate::parse::{Attribute, Decl, HOLE, PhpFile, argument};
use crate::paths::file_name;
use crate::views::Kind;

/// One command: its name, `None` when the text of the code does not give
/// it, and the method that runs it (31e, D579).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Command {
    pub name: Option<String>,
    pub method: Option<String>,
}

/// The pattern of the commands of a framework (03c).
pub(crate) fn pattern(kind: Kind) -> &'static str {
    match kind {
        Kind::Laravel => "laravel-command",
        Kind::Symfony => "symfony-command",
        Kind::Cake => "cakephp-command",
    }
}

/// The name of a command: the first word of a signature, and the first name
/// before its other names (`app:close|app:end`).
pub(crate) fn name(text: &str) -> Option<String> {
    let word = text.split_whitespace().next()?;
    let word = word.split('|').find(|name| !name.is_empty())?;
    (!word.contains(HOLE)).then(|| word.to_owned())
}

/// The names that `$commands->add('x', X::class)` of CakePHP gives to each
/// class.
pub(crate) type Added = BTreeMap<String, Vec<String>>;

pub(crate) fn added<'a>(files: impl Iterator<Item = &'a PhpFile>) -> Added {
    let mut found = Added::new();
    for (name, class) in files.flat_map(|file| &file.added) {
        found.entry(class.clone()).or_default().push(name.clone());
    }
    found
}

fn first(attribute: &Attribute) -> Option<String> {
    let value = argument(&attribute.args, 0, "name").or_else(|| {
        // `#[Signature(signature: 'x')]`.
        argument(&attribute.args, 0, "signature")
    });
    name(&value?.open())
}

/// The commands of one class of a kept file. `inherited` is true when a
/// base class of the app gives the name.
pub(crate) fn of_class(
    kind: Kind,
    path: &str,
    decl: &Decl,
    added: &Added,
    inherited: impl Fn(&Decl) -> bool,
) -> Vec<Command> {
    let is = |attribute: &&Attribute| {
        attribute.name == "Symfony\\Component\\Console\\Attribute\\AsCommand"
            || (kind == Kind::Laravel
                && attribute.name == "Illuminate\\Console\\Attributes\\Signature")
    };
    let mut found: Vec<Command> = decl
        .attributes
        .iter()
        .filter(is)
        .map(|attribute| Command {
            name: first(attribute),
            method: attribute.method.clone(),
        })
        .collect();
    if !found.is_empty() || decl.is_abstract {
        return found;
    }
    let one = |name| Command { name, method: None };
    if kind == Kind::Cake {
        let words = path
            .rsplit_once("src/Command/")
            .filter(|(_, rest)| !rest.contains('/'))
            .and_then(|_| file_name(path).strip_suffix("Command.php"))
            .filter(|words| !words.is_empty() && !decl.extends.is_empty());
        if let Some(names) = added.get(&decl.name) {
            found.extend(names.iter().map(|name| one(Some(name.clone()))));
        } else if let Some(words) = words {
            let own = decl.texts.iter().find(|(from, _)| from == "defaultName()");
            found.push(one(match own {
                Some((_, text)) if text.contains(HOLE) => None,
                Some((_, text)) => Some(text.clone()),
                None if inherited(decl) => None,
                None => Some(delimited(words, '_')),
            }));
        }
        return found;
    }
    let is_command = decl.extends.iter().any(|name| name.ends_with("Command"))
        || path.contains("/Console/Commands/");
    if !is_command {
        return found;
    }
    let members: &[&str] = match kind {
        Kind::Laravel => &["$signature", "$name"],
        _ => &["$defaultName", "setName()"],
    };
    let text = members
        .iter()
        .find_map(|member| decl.texts.iter().find(|(from, _)| from == member));
    found.extend(text.map(|(_, text)| one(name(text))));
    found
}

#[cfg(test)]
mod tests;
