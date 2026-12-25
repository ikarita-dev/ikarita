//! The methods that a class has too when a class above or a module has them
//! (33h): one counts for each use of the class only when some code calls it
//! with no word on which class it is.

use std::collections::{HashMap, HashSet};

use super::classes::{Classes, Role};
use crate::parse::{Chain, Macro, Root};

/// The names that the files call.
pub(super) struct Overridden<'f> {
    /// `call` and `self.call` in the code of each file: on its own object.
    own: HashMap<&'f str, HashSet<&'f str>>,
    /// `kind.new.call`: on an object that the code does not name.
    open: HashMap<&'f str, HashSet<&'f str>>,
    /// The files that name each class.
    named_by: HashMap<&'f str, Vec<&'f str>>,
}

/// The calls of a chain on an object whose class the code does not name:
/// not `Finder.call` and not `Finder.new.call`.
fn open_calls<'f>(chain: &'f Chain, is_class: bool) -> impl Iterator<Item = &'f str> {
    let named = match chain.links.first() {
        Some(first) if is_class && first.name == "new" => 2,
        _ => usize::from(is_class),
    };
    let links = chain.links.iter().skip(named);
    links.flat_map(|link| {
        let sent = link.words.first().filter(|_| link.name.ends_with("send"));
        std::iter::once(link.name.as_str()).chain(sent.map(String::as_str))
    })
}

/// True for `Preloader`, and not for `RUNNER`, which can hold any object.
fn is_class_name(name: &str) -> bool {
    let last = name.rsplit("::").next().unwrap_or(name);
    last.chars().any(|own| own.is_ascii_lowercase())
}

/// The modules that the classes of a file take in.
fn modules(macros: &[Macro]) -> HashSet<&str> {
    let taken = macros
        .iter()
        .filter(|own| matches!(own.name.as_str(), "include" | "prepend" | "extend"));
    taken
        .flat_map(|own| own.args.iter().map(String::as_str))
        .collect()
}

impl<'f> Overridden<'f> {
    pub(super) fn new(classes: &Classes<'f>) -> Self {
        let mut all = Overridden {
            own: HashMap::new(),
            open: HashMap::new(),
            named_by: HashMap::new(),
        };
        for (path, class) in classes.files() {
            let own = all.own.entry(path).or_default();
            let open = all.open.entry(path).or_default();
            let inside = &class.file.inside;
            // `before_validation :clean` runs the method too.
            own.extend(
                inside
                    .macros
                    .iter()
                    .flat_map(|own| own.args.iter().map(String::as_str)),
            );
            let modules = modules(&inside.macros);
            for member in &inside.members {
                let nesting = &inside.nestings[member.nesting as usize];
                let sets = member.sets.iter().map(|(_, chain)| chain);
                for chain in member.chains.iter().chain(sets) {
                    let mut is_class = false;
                    match &chain.root {
                        Root::Const(name) => {
                            // A class of a gem is a known class too.
                            is_class = is_class_name(name);
                            // `include Words` gives no object of `Words`.
                            let is_taken = member.name.is_empty()
                                && chain.links.is_empty()
                                && modules.contains(name.as_str());
                            if let Some(to) = classes.of(name, nesting).filter(|_| !is_taken) {
                                is_class = true;
                                let by = all.named_by.entry(to).or_default();
                                if by.last() != Some(&path) {
                                    by.push(path);
                                }
                            }
                        }
                        Root::Name(link) => {
                            own.insert(&link.name);
                        }
                        Root::This => {
                            own.extend(chain.links.first().map(|link| link.name.as_str()));
                        }
                        _ => {}
                    }
                    open.extend(open_calls(chain, is_class));
                }
            }
        }
        all
    }

    /// True when a class above calls the method, or a file that names the
    /// class or one above calls it on an object with no known class.
    pub(super) fn is_called(&self, classes: &Classes<'f>, path: &str, name: &str) -> bool {
        let name = name.strip_prefix("self.").unwrap_or(name);
        let has = |all: &HashMap<&str, HashSet<&str>>, path: &str| {
            all.get(path).is_some_and(|names| names.contains(name))
        };
        let line = classes.line(path);
        line.iter().skip(1).any(|above| has(&self.own, above))
            || line.iter().any(|own| {
                let by = self.named_by.get(own).into_iter().flatten();
                by.copied().chain([*own]).any(|by| has(&self.open, by))
            })
    }

    /// True for a class whose methods Rails calls by their names.
    pub(super) fn is_of_rails(role: Role) -> bool {
        matches!(role, Role::Model | Role::Controller)
    }
}
