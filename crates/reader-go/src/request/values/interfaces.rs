//! The functions behind a method of an interface: each type of the
//! repository that has the methods that the interface asks.

use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

use super::{Value, Values};
use crate::request::index::{Member, Ty};
use crate::request::outline::TypeKind;

impl<'a> Values<'_, 'a> {
    /// The functions of the repository that a value runs: one of them is
    /// sure, and each of more than one is not.
    pub(in crate::request) fn functions(&self, value: &Value) -> Vec<(usize, bool)> {
        match value {
            Value::Function(own) => vec![(*own, true)],
            Value::Interface(ty, name) => {
                let types = self.implementations(*ty);
                let methods =
                    types
                        .iter()
                        .map(|own| match self.index.member(&Ty::Own(*own), name) {
                            Some(Member::Method(method)) => Some(method),
                            _ => None,
                        });
                // A type that embeds another one gives the same method.
                let methods: BTreeSet<Option<usize>> = methods.collect();
                let sure = methods.len() == 1;
                methods
                    .into_iter()
                    .flatten()
                    .map(|own| (own, sure))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// The types of the repository with each method of an interface.
    fn implementations(&self, interface: usize) -> Rc<Vec<usize>> {
        if let Some(own) = self.makers.borrow().get(&interface) {
            return own.clone();
        }
        let sets = self.sets.get_or_init(|| self.method_sets());
        let asked = &sets[interface];
        let is_type = |ty: &usize| {
            !matches!(self.index.types[*ty].item.kind, TypeKind::Interface(..))
                && !asked.is_empty()
                && asked.is_subset(&sets[*ty])
                && asked
                    .iter()
                    .all(|name| self.has_shape(interface, *ty, name))
        };
        let all: Vec<usize> = (0..sets.len()).filter(is_type).collect();
        // A type that only a test needs is no way of a request.
        let real = all.iter().copied().filter(|ty| !self.is_double(*ty));
        let real: Vec<usize> = real.collect();
        let own = Rc::new(if real.is_empty() { all } else { real });
        self.makers.borrow_mut().insert(interface, own.clone());
        own
    }

    /// True when the method of a type has the parameters and the results
    /// that the interface asks. A type that the reader does not know fits.
    fn has_shape(&self, interface: usize, ty: usize, name: &str) -> bool {
        let index = self.index;
        let asked = index.member(&Ty::Own(interface), name);
        let given = index.member(&Ty::Own(ty), name);
        let (Some(Member::Interface(asked)), Some(Member::Method(given))) = (asked, given) else {
            return true;
        };
        let from = &index.types[asked];
        let TypeKind::Interface(methods, _) = &from.item.kind else {
            return true;
        };
        let Some(asked) = methods.iter().find(|own| own.0 == name) else {
            return true;
        };
        let to = &index.functions[given];
        [
            (&asked.1, &to.item.parameters),
            (&asked.2, &to.item.results),
        ]
        .into_iter()
        .all(|(asked, given)| {
            asked.len() == given.len()
                && asked.iter().zip(given).all(|(asked, given)| {
                    match (index.ty(asked, from.file), index.ty(given, to.file)) {
                        (Some(asked), Some(given)) => asked == given,
                        _ => true,
                    }
                })
        })
    }

    fn is_double(&self, ty: usize) -> bool {
        let source = &self.index.types[ty];
        let package = self.index.files[source.file].package;
        [source.item.name.as_str(), self.index.packages[package].0]
            .iter()
            .any(|name| {
                let name = name.to_ascii_lowercase();
                ["mock", "fake", "stub"]
                    .iter()
                    .any(|own| name.contains(own))
            })
    }

    fn method_sets(&self) -> Vec<HashSet<&'a str>> {
        let index = self.index;
        let mut sets: Vec<HashSet<&'a str>> = vec![HashSet::new(); index.types.len()];
        let mut inside: Vec<Vec<usize>> = vec![Vec::new(); index.types.len()];
        for ((ty, name), _) in index.all_methods() {
            sets[*ty].insert(name);
        }
        for (at, source) in index.types.iter().enumerate() {
            let own = |text| match index.ty(text, source.file) {
                Some(Ty::Own(own)) => Some(own),
                _ => None,
            };
            match &source.item.kind {
                TypeKind::Struct(fields) => {
                    let embedded = fields.iter().filter(|own| own.0.is_empty());
                    inside[at].extend(embedded.filter_map(|(_, text)| own(text)));
                }
                TypeKind::Interface(methods, embedded) => {
                    sets[at].extend(methods.iter().map(|own| own.0.as_str()));
                    inside[at].extend(embedded.iter().filter_map(own));
                }
                TypeKind::Of(..) => {}
            }
        }
        // The methods of the embedded types, at each depth.
        for at in 0..sets.len() {
            let mut front = inside[at].clone();
            let mut seen = HashSet::from([at]);
            while let Some(own) = front.pop() {
                if seen.insert(own) {
                    let more: Vec<&str> = sets[own].iter().copied().collect();
                    sets[at].extend(more);
                    front.extend(&inside[own]);
                }
            }
        }
        sets
    }
}
