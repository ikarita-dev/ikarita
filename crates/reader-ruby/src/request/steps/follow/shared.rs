//! The methods that two controllers give to their views with one name (33h):
//! a partial has the one of the controller that shows the page.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::Stop;

use super::super::Steps;
use super::Follow;

/// The names that each view asks of its controller, each with the
/// controllers that have a method with this name.
pub(super) type Asked<'f> = BTreeSet<(String, String, Vec<&'f str>)>;

impl Follow<'_> {
    /// The steps from each method that shows a page to the methods that the
    /// page and its partials ask of the controller. The steps between the
    /// views must be known.
    pub(in super::super) fn of_controllers(&self, steps: &mut Steps) {
        let asked = self.asked.borrow();
        if asked.is_empty() {
            return;
        }
        let is_view = |stop: &Stop| super::super::is_view(self.pages.app, &stop.path);
        let mut next: HashMap<&Stop, Vec<(&Stop, bool)>> = HashMap::new();
        let mut shows: BTreeMap<(&Stop, &Stop), bool> = BTreeMap::new();
        for ((from, to), sure) in steps.0.iter().filter(|((_, to), _)| is_view(to)) {
            if is_view(from) {
                next.entry(from).or_default().push((to, *sure));
            } else {
                shows.insert((from, to), *sure);
            }
        }
        // Each view with the methods that can show it, false when a step on
        // the way is not sure.
        let mut by: HashMap<&str, BTreeMap<&Stop, bool>> = HashMap::new();
        for ((from, page), sure) in shows {
            let mut open = vec![(page, sure)];
            while let Some((view, sure)) = open.pop() {
                let known = by.entry(&view.path).or_default().entry(from);
                let mut is_new = false;
                let known = known.or_insert_with(|| {
                    is_new = true;
                    sure
                });
                if is_new || (sure && !*known) {
                    *known |= sure;
                    let to = next.get(view).into_iter().flatten();
                    open.extend(to.map(|(to, own)| (*to, sure && *own)));
                }
            }
        }
        let mut found = Vec::new();
        for (view, name, owners) in asked.iter() {
            let from = by.get(view.as_str()).into_iter().flatten();
            let own: Vec<_> = from
                .filter_map(|(from, sure)| {
                    let (owner, _) = self.classes.method(&from.path, name)?;
                    owners.contains(&owner).then_some((*from, owner, *sure))
                })
                .collect();
            if own.is_empty() {
                // The map does not know who shows it.
                for owner in owners {
                    found.push((Stop::file(view), Stop::member(owner, name), false));
                }
            }
            for (from, owner, sure) in own {
                found.push((from.clone(), Stop::member(owner, name), sure));
            }
        }
        for (from, to, sure) in found {
            steps.add(&from, to, sure);
        }
    }
}
