//! The functions that a variable of a package keeps in a list or a map
//! (33e, D872): `var rules = map[string]rule{"trim": {apply: trim}}`.

use std::collections::HashSet;

use super::{Own, Reach};
use crate::request::handlers::Unit;
use crate::request::outline::{At, Step};
use crate::request::values::Value;

impl Reach<'_, '_, '_> {
    /// Code that names the variable can run each function in it. No step is
    /// sure: a value of the running program chooses one.
    pub(super) fn kept(&self, function: usize, at: At, own: &mut Own) {
        let index = self.values.index;
        let mut front = vec![(function, at, false)];
        let mut seen = HashSet::new();
        while let Some((function, at, inside)) = front.pop() {
            if !seen.insert((function, at)) {
                continue;
            }
            match index.step(function, at) {
                Some(Step::Variable(all)) => {
                    front.extend(all.iter().map(|own| (function, *own, inside)));
                }
                Some(Step::Make(_, fields)) => {
                    front.extend(fields.iter().map(|(_, own)| (function, *own, true)));
                }
                // One function alone is a call, not a list.
                Some(_) if inside => {
                    if let Some((function, at)) = self.values.global(function, at) {
                        front.push((function, at, true));
                        continue;
                    }
                    let unit = match self.values.value(function, at) {
                        Value::Function(function) => Unit {
                            function,
                            closure: None,
                        },
                        Value::Closure(function, closure) => Unit {
                            function,
                            closure: Some(closure),
                        },
                        _ => continue,
                    };
                    own.units.entry(unit).or_default();
                }
                _ => {}
            }
        }
    }
}
