//! The resolution of the pattern `cobra-command` (05c, "cobra commands",
//! steps 3 and 4): the command that each expression names, and the steps
//! of the tree from the calls `AddCommand`.

use super::collect::{Bound, Collected, Collector, Ref};

impl Collector {
    /// The command that a reference names. A constructor resolves to the
    /// command of its first return; the walk through names stops after as
    /// many steps as there are functions, so that no loop can run on.
    pub(super) fn resolve(&self, reference: &Ref) -> Option<usize> {
        let mut at = reference.clone();
        for _ in 0..=self.locals.len() + 1 {
            at = match at {
                Ref::Command(command) => return Some(command),
                Ref::Other => return None,
                Ref::Name(function, name) => {
                    let local = function.and_then(|number| self.locals.get(number)?.get(&name));
                    match local {
                        Some(Bound::Command(command)) => return Some(*command),
                        Some(Bound::Call(called)) => Ref::Call(called.clone()),
                        None => return self.package.get(&name).copied(),
                    }
                }
                Ref::Call(called) => {
                    let number = self.constructors.get(&called)?;
                    self.returns.get(number)?.clone()
                }
            };
        }
        None
    }

    pub(crate) fn resolve_all(self) -> Collected {
        let mut steps = Vec::new();
        let mut not_found = Vec::new();
        for add in &self.adds {
            let parent = self.resolve(&add.parent);
            for (child, line) in &add.children {
                match (parent, self.resolve(child)) {
                    (Some(parent), Some(child)) => steps.push((parent, child)),
                    _ => not_found.push((add.file, *line)),
                }
            }
        }
        Collected {
            commands: self.commands,
            steps,
            not_found,
        }
    }
}
