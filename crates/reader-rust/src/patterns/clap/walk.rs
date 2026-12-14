//! The walk of the pattern `clap-command` (04d, steps 4 to 8): from each
//! root down its subcommand enums, with a stack of its own. A label is
//! made only when its command is walked, inside the budget.

use std::rc::Rc;

use ikarita_model::{Budget, PatternFound, PatternItem, Place};

use super::case::variant_name;
use super::collect::{Body, Items, SubField, VariantKind};
use crate::patterns::RustUnit;

/// The entry of a subcommand enum that the crate does not have.
pub(crate) const NOT_FOUND: &str = "clap subcommands that the map does not find";

/// The walk of the commands of a unit, with what it found and what it
/// made, for the tests.
#[cfg(test)]
pub(crate) fn find_with<'a>(unit: &'a RustUnit, budget: &'a mut Budget) -> Walk<'a> {
    walk_items(unit, Items::of(unit), budget)
}

/// The walk of the commands from the items of a unit.
pub(crate) fn walk_items<'a>(unit: &'a RustUnit, items: Items, budget: &'a mut Budget) -> Walk<'a> {
    let roots: Vec<usize> = items
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.parser)
        .map(|(at, _)| at)
        .collect();
    let mut walk = Walk {
        unit,
        items,
        found: PatternFound::default(),
        budget,
        label_bytes: 0,
        peak: 0,
    };
    for root in roots {
        let command = Command {
            above: Rc::from(""),
            what: What::Root(root),
            path: None,
            depth: 0,
        };
        if !walk.command(command) {
            break;
        }
    }
    walk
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

/// What a command is: a root, or a variant of an enum.
#[derive(Clone, Copy)]
enum What {
    Root(usize),
    Variant { item: usize, variant: usize },
}

/// One command to walk. Its label is made only when it is walked, from
/// the label of its parent and its own name.
pub(crate) struct Command {
    above: Rc<str>,
    what: What,
    path: Option<Rc<Link>>,
    depth: usize,
}

pub(crate) struct Walk<'a> {
    unit: &'a RustUnit,
    items: Items,
    pub found: PatternFound,
    budget: &'a mut Budget,
    /// The bytes of each label that the walk made.
    pub label_bytes: usize,
    /// The most commands on the stack at one time.
    pub peak: usize,
}

impl Walk<'_> {
    fn place(&self, file: usize, line: u32) -> Place {
        Place::line(self.unit.path(file), line)
    }

    /// True when the item is on the path; takes one step for each link.
    fn on_path(&mut self, mut path: Option<&Rc<Link>>, item: usize) -> Option<bool> {
        while let Some(link) = path {
            if !self.budget.steps(1) {
                return None;
            }
            if link.item == item {
                return Some(true);
            }
            path = link.up.as_ref();
        }
        Some(false)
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

    /// The name, the file, the line and the subcommands of a command.
    fn parts_of(&self, what: What) -> Option<(String, usize, u32, Subs)> {
        match what {
            What::Root(at) => {
                let item = self.items.items.get(at)?;
                let subs = match &item.body {
                    Body::Struct(Some(field)) => Subs::Field(field.clone(), item.file),
                    Body::Struct(None) => Subs::None,
                    Body::Enum { .. } => Subs::Enum(at),
                };
                let name = item
                    .command_name
                    .clone()
                    .unwrap_or_else(|| self.unit.package.clone());
                Some((name, item.file, item.line, subs))
            }
            What::Variant { item, variant } => {
                let found = self.items.items.get(item)?;
                let Body::Enum {
                    rename_all,
                    variants,
                    ..
                } = &found.body
                else {
                    return None;
                };
                let variant = variants.get(variant)?;
                let subs = match &variant.kind {
                    VariantKind::Sub(field) => Subs::Field(field.clone(), found.file),
                    VariantKind::Tuple(Some(name)) => self.tuple_subs(name, found.file),
                    _ => Subs::None,
                };
                let name = variant
                    .command_name
                    .clone()
                    .unwrap_or_else(|| variant_name(&variant.ident, rename_all.as_deref()));
                Some((name, found.file, variant.line, subs))
            }
        }
    }

    /// Walks the command and each command below it. False when the
    /// budget is at its end.
    fn command(&mut self, root: Command) -> bool {
        let mut stack = vec![root];
        while let Some(command) = stack.pop() {
            if !self.budget.steps(1) {
                return false;
            }
            let Some((name, file, line, subs)) = self.parts_of(command.what) else {
                continue;
            };
            let entry_point = match &subs {
                Subs::None => true,
                Subs::Field(field, _) => field.optional,
                Subs::Enum(_) => false,
            };
            let length = if command.above.is_empty() {
                name.len()
            } else {
                command.above.len() + 1 + name.len()
            };
            let taken = if entry_point {
                self.budget.item(length)
            } else {
                self.budget.bytes(length)
            };
            if !taken {
                return false;
            }
            let label: Rc<str> = if command.above.is_empty() {
                Rc::from(name)
            } else {
                Rc::from(format!("{} {name}", command.above))
            };
            self.label_bytes += label.len();
            if entry_point {
                let place = self.place(file, line);
                self.found.items.push(PatternItem {
                    label: label.to_string(),
                    place,
                });
            }
            let item = match &subs {
                Subs::None => None,
                Subs::Field(field, file) => self.enum_of(field, *file),
                Subs::Enum(item) => Some(*item),
            };
            if let Some(item) = item
                && !self.expand(&command, label, item, &mut stack)
            {
                return false;
            }
            self.peak = self.peak.max(stack.len());
        }
        true
    }

    /// Puts the commands of the enum on the stack, with the commands of
    /// its flattened enums. Each flattened enum is on the path before any
    /// variant is pushed, so that the order of the variants does not
    /// change the check of a loop. False when the budget is at its end.
    fn expand(
        &mut self,
        parent: &Command,
        label: Rc<str>,
        item: usize,
        stack: &mut Vec<Command>,
    ) -> bool {
        match self.on_path(parent.path.as_ref(), item) {
            None => return false,
            Some(true) => return true,
            Some(false) => {}
        }
        let mut path = Some(Rc::new(Link {
            item,
            up: parent.path.clone(),
        }));
        let mut enums = vec![item];
        let mut next = 0;
        while let Some(&at) = enums.get(next) {
            next += 1;
            let Some(found) = self.items.items.get(at) else {
                continue;
            };
            let file = found.file;
            let flattened: Vec<SubField> = match &found.body {
                Body::Enum { variants, .. } => variants
                    .iter()
                    .filter_map(|variant| match &variant.kind {
                        VariantKind::Flatten(field) => Some(field.clone()),
                        _ => None,
                    })
                    .collect(),
                Body::Struct(_) => Vec::new(),
            };
            for field in flattened {
                let Some(inner) = self.enum_of(&field, file) else {
                    continue;
                };
                match self.on_path(path.as_ref(), inner) {
                    None => return false,
                    Some(true) => {}
                    Some(false) => {
                        path = Some(Rc::new(Link {
                            item: inner,
                            up: path,
                        }));
                        enums.push(inner);
                    }
                }
            }
        }
        for at in enums {
            let Some(Body::Enum { variants, .. }) = self.items.items.get(at).map(|item| &item.body)
            else {
                continue;
            };
            for (variant, found) in variants.iter().enumerate() {
                if matches!(found.kind, VariantKind::Skip | VariantKind::Flatten(_)) {
                    continue;
                }
                stack.push(Command {
                    above: Rc::clone(&label),
                    what: What::Variant { item: at, variant },
                    path: path.clone(),
                    depth: parent.depth + 1,
                });
            }
        }
        true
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
