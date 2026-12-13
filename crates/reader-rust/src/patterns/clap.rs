//! The pattern `clap-command` (04d, "clap derive commands"): the commands
//! of the derive style of clap, from each root down its subcommand enums.
//! The walk uses a stack of its own, not recursion.

mod case;
mod collect;

use std::rc::Rc;

use ikarita_model::{Budget, Gives, Interface, PatternFound, PatternItem, Place};

use self::case::variant_name;
use self::collect::{Body, Items, SubField, VariantKind};
use super::{RustPattern, RustUnit};

/// The entry of a subcommand enum that the crate does not have.
const NOT_FOUND: &str = "clap subcommands that the map does not find";

pub(crate) struct ClapCommand;

impl RustPattern for ClapCommand {
    fn id(&self) -> &'static str {
        "clap-command"
    }

    fn gives(&self) -> Gives {
        Gives::Entry(Interface::Cli)
    }

    fn library(&self) -> &'static str {
        "clap"
    }

    fn find(&self, unit: &RustUnit, budget: &mut Budget) -> PatternFound {
        let items = Items::of(unit);
        let mut walk = Walk {
            unit,
            items: &items,
            found: PatternFound::default(),
            budget,
        };
        for (at, item) in items.items.iter().enumerate() {
            if !item.parser {
                continue;
            }
            let subs = match &item.body {
                Body::Struct(Some(field)) => Subs::Field(field.clone(), item.file),
                Body::Struct(None) => Subs::None,
                Body::Enum { .. } => Subs::Enum(at),
            };
            let name = item
                .command_name
                .clone()
                .unwrap_or_else(|| unit.package.clone());
            let root = Command {
                label: name,
                file: item.file,
                line: item.line,
                subs,
                path: None,
                depth: 0,
            };
            if !walk.command(root) {
                break;
            }
        }
        walk.found
    }
}

/// The subcommands of a command.
enum Subs {
    None,
    /// A field `#[command(subcommand)]`, in the file of this index.
    Field(SubField, usize),
    /// The enum at this index: a root enum.
    Enum(usize),
}

/// The enums on the path from the root, as a list that the commands
/// below share.
struct Link {
    item: usize,
    up: Option<Rc<Link>>,
}

fn on_path(mut path: Option<&Rc<Link>>, item: usize) -> bool {
    while let Some(link) = path {
        if link.item == item {
            return true;
        }
        path = link.up.as_ref();
    }
    false
}

/// One command to walk.
struct Command {
    label: String,
    file: usize,
    line: u32,
    subs: Subs,
    path: Option<Rc<Link>>,
    depth: usize,
}

struct Walk<'a> {
    unit: &'a RustUnit,
    items: &'a Items,
    found: PatternFound,
    budget: &'a mut Budget,
}

impl Walk<'_> {
    fn place(&self, file: usize, line: u32) -> Place {
        let path = self
            .unit
            .files
            .get(file)
            .map_or("", |file| file.path.as_str());
        Place::line(path, line)
    }

    /// The enum that a field names, or the entry when the crate has none.
    fn enum_of(&mut self, field: &SubField, file: usize) -> Option<usize> {
        let found = field
            .type_name
            .as_deref()
            .and_then(|name| self.items.subcommand_enum(name, file));
        if found.is_none() {
            let place = self.place(file, field.line);
            self.found.entry(NOT_FOUND, place);
        }
        found
    }

    /// Walks the command and each command below it. False when the
    /// budget is at its end.
    fn command(&mut self, root: Command) -> bool {
        let mut stack = vec![root];
        while let Some(command) = stack.pop() {
            if !self.budget.take(command.label.len() + command.depth) {
                return false;
            }
            let item = match &command.subs {
                Subs::None => None,
                Subs::Field(field, file) => {
                    if field.optional {
                        self.entry_point(&command);
                    }
                    self.enum_of(field, *file)
                }
                Subs::Enum(item) => Some(*item),
            };
            if matches!(command.subs, Subs::None) {
                self.entry_point(&command);
            }
            if let Some(item) = item {
                self.expand(&command, item, &mut stack);
            }
        }
        true
    }

    fn entry_point(&mut self, command: &Command) {
        let place = self.place(command.file, command.line);
        self.found.items.push(PatternItem {
            label: command.label.clone(),
            place,
        });
    }

    /// Puts the commands of the enum, with the commands of its flattened
    /// enums, on the stack. An enum already on the path is not walked
    /// again.
    fn expand(&mut self, parent: &Command, item: usize, stack: &mut Vec<Command>) {
        if on_path(parent.path.as_ref(), item) {
            return;
        }
        let mut path = Some(Rc::new(Link {
            item,
            up: parent.path.clone(),
        }));
        let mut enums = vec![item];
        while let Some(at) = enums.pop() {
            let Some(found) = self.items.items.get(at) else {
                continue;
            };
            let Body::Enum {
                rename_all,
                variants,
                ..
            } = &found.body
            else {
                continue;
            };
            for variant in variants {
                let subs = match &variant.kind {
                    VariantKind::Skip => continue,
                    VariantKind::Flatten(field) => {
                        if let Some(inner) = self.enum_of(field, found.file)
                            && !on_path(path.as_ref(), inner)
                        {
                            path = Some(Rc::new(Link {
                                item: inner,
                                up: path,
                            }));
                            enums.push(inner);
                        }
                        continue;
                    }
                    VariantKind::Sub(field) => Subs::Field(field.clone(), found.file),
                    VariantKind::Tuple(Some(name)) => self.tuple_subs(name, found.file),
                    VariantKind::Tuple(None) | VariantKind::Plain => Subs::None,
                };
                let name = variant
                    .command_name
                    .clone()
                    .unwrap_or_else(|| variant_name(&variant.ident, rename_all.as_deref()));
                stack.push(Command {
                    label: format!("{} {name}", parent.label),
                    file: found.file,
                    line: variant.line,
                    subs,
                    path: path.clone(),
                    depth: parent.depth + 1,
                });
            }
        }
    }

    /// The subcommands of a tuple variant whose one field names a struct
    /// with a subcommand field.
    fn tuple_subs(&self, name: &str, file: usize) -> Subs {
        let Some(at) = self.items.structure(name, file) else {
            return Subs::None;
        };
        match self.items.items.get(at) {
            Some(found) => match &found.body {
                Body::Struct(Some(field)) => Subs::Field(field.clone(), found.file),
                _ => Subs::None,
            },
            None => Subs::None,
        }
    }
}

#[cfg(test)]
mod tests;
