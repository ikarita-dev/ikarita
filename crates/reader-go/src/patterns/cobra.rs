//! The pattern `cobra-command` (05c, "cobra commands", steps 5 to 7): the
//! roots of the tree of commands, and a walk from each root, with a stack
//! of its own.

mod collect;
mod literal;
mod resolve;

use std::rc::Rc;

use ikarita_model::{Budget, Gives, Interface, PatternFound, PatternItem, Place};

use self::collect::{Collect, Collected};
use self::literal::is_cobra;
use super::{GoPattern, GoSearch, GoUnit};
use crate::parse::Syntax;

/// The entry of a child or a parent that cannot be resolved.
pub(crate) const NOT_FOUND: &str = "cobra subcommands that the map does not find";

/// The entry of a command with no name.
pub(crate) const NO_NAME: &str = "cobra commands whose Use is not a string literal";

pub(crate) struct CobraCommand;

/// The commands on the path from a root, as a list that the commands
/// below share.
struct Link {
    command: usize,
    up: Option<Rc<Link>>,
}

/// One command to visit: the command, the label of its parent, the path
/// above it and its depth.
type Visit = (usize, Rc<str>, Option<Rc<Link>>, usize);

fn on_path(mut path: Option<&Rc<Link>>, command: usize) -> bool {
    while let Some(link) = path {
        if link.command == command {
            return true;
        }
        path = link.up.as_ref();
    }
    false
}

impl GoPattern for CobraCommand {
    fn id(&self) -> &'static str {
        "cobra-command"
    }

    fn gives(&self) -> Gives {
        Gives::Entry(Interface::Cli)
    }

    fn library(&self) -> Option<fn(&str) -> bool> {
        // cobra turns on only for its exact path (05c).
        Some(is_cobra)
    }

    fn search(&self, budget: Budget) -> Box<dyn GoSearch> {
        Box::new(CobraSearch {
            collect: Collect::default(),
            budget,
        })
    }
}

/// The search of the commands of a package: the two sweeps of the
/// collection, then the walk from each root, with no syntax tree.
struct CobraSearch {
    collect: Collect,
    budget: Budget,
}

impl GoSearch for CobraSearch {
    fn sweeps(&self) -> usize {
        2
    }

    fn file(&mut self, sweep: usize, at: usize, _: &str, syntax: &Syntax) {
        if sweep == 0 {
            self.collect.first(at, syntax);
        } else {
            self.collect.second(at, syntax);
        }
    }

    fn after(&mut self, sweep: usize) {
        if sweep == 0 {
            self.collect.between();
        }
    }

    fn end(self: Box<Self>, unit: &GoUnit) -> (PatternFound, Budget) {
        let CobraSearch {
            collect,
            mut budget,
        } = *self;
        let found = walk(unit, collect.resolve(), &mut budget);
        (found, budget)
    }
}

/// The walk from each root of the commands (05c, steps 5 to 7).
fn walk(unit: &GoUnit, collected: Collected, budget: &mut Budget) -> PatternFound {
    let path_of = |file: usize| unit.files.get(file).map_or("", |file| file.path.as_str());
    let mut found = PatternFound::default();
    for (file, line) in &collected.not_found {
        found.entry(NOT_FOUND, Place::line(path_of(*file), *line));
    }
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); collected.commands.len()];
    let mut is_child = vec![false; collected.commands.len()];
    for (parent, child) in &collected.steps {
        if let Some(list) = children.get_mut(*parent) {
            list.push(*child);
        }
        if let Some(flag) = is_child.get_mut(*child) {
            *flag = true;
        }
    }
    for root in (0..collected.commands.len()).filter(|at| !is_child[*at]) {
        let mut stack: Vec<Visit> = vec![(root, Rc::from(""), None, 0)];
        while let Some((at, above, path, depth)) = stack.pop() {
            // The budget is taken before each piece of work: the step,
            // the check of the path, and the label.
            if !budget.steps(1 + depth) {
                return found;
            }
            let Some(command) = collected.commands.get(at) else {
                continue;
            };
            if on_path(path.as_ref(), at) {
                continue;
            }
            let Some(name) = &command.name else {
                found.entry(
                    NO_NAME,
                    Place::line(path_of(command.file), command.literal_line),
                );
                continue;
            };
            let below = children.get(at).map_or(&[][..], Vec::as_slice);
            let entry_point = below.is_empty() || command.runs;
            let length = if above.is_empty() {
                name.len()
            } else {
                above.len() + 1 + name.len()
            };
            let taken = if entry_point {
                budget.item(length)
            } else {
                budget.bytes(length)
            };
            if !taken {
                return found;
            }
            let label: Rc<str> = if above.is_empty() {
                Rc::from(name.as_str())
            } else {
                Rc::from(format!("{above} {name}"))
            };
            if entry_point {
                found.items.push(PatternItem {
                    label: label.to_string(),
                    place: Place::line(path_of(command.file), command.line),
                });
            }
            let link = Some(Rc::new(Link {
                command: at,
                up: path,
            }));
            for child in below.iter().rev() {
                stack.push((*child, Rc::clone(&label), link.clone(), depth + 1));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests;
