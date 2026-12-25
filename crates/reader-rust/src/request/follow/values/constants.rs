//! The constants that a path names: one, or with a trait the one of each
//! type that implements it (`Self::Dialect::ALL`).

use std::collections::BTreeMap;

use super::run::Run;
use super::{Follower, Value};
use crate::request::follow::names::{Def, Space};
use crate::request::outline::Names;

impl Follower<'_> {
    pub(super) fn constants(&self, names: &Names, module: usize) -> Vec<usize> {
        match self.index.resolve(module, names, Space::Value) {
            Some(Def::Constant(own)) => vec![own],
            Some(Def::Member(ty, name)) => self.constants_of(ty, &name),
            Some(_) => Vec::new(),
            None => self.of_associated(names, module).unwrap_or_default(),
        }
    }

    fn constants_of(&self, ty: usize, name: &str) -> Vec<usize> {
        let index = self.index;
        let own = |ty: &usize| index.own_constants.get(&(*ty, name)).copied();
        let types = index.is_trait(ty).then(|| index.implementers.get(&ty));
        let types = types.flatten().into_iter().flatten();
        own(&ty).into_iter().chain(types.filter_map(own)).collect()
    }

    /// `Database::Dialect::ALL`: the type that the trait or the type gives
    /// this name.
    fn of_associated(&self, names: &Names, module: usize) -> Option<Vec<usize>> {
        let (name, holder) = names.split_last()?;
        let (associated, holder) = holder.split_last()?;
        let Def::Type(ty) = self.index.resolve(module, holder, Space::Type)? else {
            return None;
        };
        let (module, given) = self.index.associated.get(&(ty, associated.as_str()))?;
        match self.typed(given, *module) {
            Value::Type(ty) => Some(self.constants_of(ty, name)),
            _ => None,
        }
    }
}

impl Run<'_, '_> {
    /// The tables of the constants. With more than one, only a table that
    /// each one names is sure.
    pub(super) fn constants(&mut self, all: &[usize]) {
        if let [one] = all {
            self.constant(*one);
            return;
        }
        let before = std::mem::take(&mut self.reached.tables);
        let mut found = Vec::new();
        for one in all {
            self.constant(*one);
            found.push(std::mem::take(&mut self.reached.tables));
        }
        let mut count = BTreeMap::new();
        for named in found
            .iter()
            .flat_map(|own| own.keys().map(|(named, _)| named))
        {
            *count.entry(named.clone()).or_insert(0) += 1;
        }
        self.reached.tables = before;
        for ((named, place), sure) in found.into_iter().flatten() {
            let sure = sure && count.get(&named) == Some(&all.len());
            *self.reached.tables.entry((named, place)).or_default() |= sure;
        }
    }
}
