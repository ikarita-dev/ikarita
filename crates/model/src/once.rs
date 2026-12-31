//! Results that a reader looks for one time each, also when they need each
//! other in a circle.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::Hash;

/// The depth of a stop at a limit: it is above each result.
const LIMIT: usize = 0;

/// The results of a search in the code, by their keys: the value of a
/// property, what a method gives. A result can need others, and these can
/// need it again. One that needed a result above it is not the last word.
///
/// Such a result waits: the search that is open now uses it again and does
/// not read the code again. Without this, the reader goes on each way
/// through the circle, and the number of ways doubles with each member.
#[derive(Debug)]
pub struct Once<K, V> {
    known: RefCell<HashMap<K, Option<V>>>,
    /// The results that wait, with the least depth that they needed.
    waits: RefCell<HashMap<K, (Option<V>, usize)>>,
    /// The results that the search is in, with their depth from 1.
    open: RefCell<HashMap<K, usize>>,
    /// The least depth that a result needed since the last one opened.
    needs: Cell<usize>,
}

impl<K, V> Default for Once<K, V> {
    fn default() -> Self {
        Once {
            known: RefCell::default(),
            waits: RefCell::default(),
            open: RefCell::default(),
            needs: Cell::new(usize::MAX),
        }
    }
}

impl<K: Clone + Eq + Hash, V: Clone> Once<K, V> {
    /// The result of a key. None for one that the search is in already.
    pub fn get(&self, key: K, find: impl FnOnce() -> Option<V>) -> Option<V> {
        self.look(key, false, find)
    }

    /// The same as `get`, for a search whose first value is always the last
    /// word, also when it needed a result that is not ready.
    pub fn first(&self, key: K, find: impl FnOnce() -> Option<V>) -> Option<V> {
        self.look(key, true, find)
    }

    /// True for a key that the search is in: what asks it is not the last
    /// word.
    pub fn is_open(&self, key: &K) -> bool {
        let depth = self.open.borrow().get(key).copied();
        if let Some(depth) = depth {
            self.need(depth);
        }
        depth.is_some()
    }

    /// True when no search is open: each result is the last word.
    pub fn is_idle(&self) -> bool {
        self.open.borrow().is_empty()
    }

    /// Says that the search stopped at a limit: no result that it is in is
    /// the last word.
    pub fn stop(&self) {
        self.need(LIMIT);
    }

    fn need(&self, depth: usize) {
        self.needs.set(self.needs.get().min(depth));
    }

    fn look(&self, key: K, keeps: bool, find: impl FnOnce() -> Option<V>) -> Option<V> {
        if let Some(known) = self.known.borrow().get(&key) {
            return known.clone();
        }
        if let Some((value, depth)) = self.waits.borrow().get(&key) {
            self.need(*depth);
            return value.clone();
        }
        if self.is_open(&key) {
            return None;
        }
        let depth = self.open.borrow().len() + 1;
        self.open.borrow_mut().insert(key.clone(), depth);
        let before = self.needs.replace(usize::MAX);
        let found = find();
        self.open.borrow_mut().remove(&key);
        let needs = Some(self.needs.get()).filter(|above| *above < depth);
        self.needs.set(before.min(needs.unwrap_or(usize::MAX)));
        self.keep(key, found.clone(), (depth, needs), keeps);
        found
    }

    fn keep(&self, key: K, found: Option<V>, at: (usize, Option<usize>), keeps: bool) {
        let (depth, needs) = at;
        let mut waits = self.waits.borrow_mut();
        let is_last = needs.is_none() || (keeps && found.is_some());
        if found.is_some() {
            // The ones with no value can have one now.
            waits.retain(|_, own| own.0.is_some());
        }
        match needs {
            // What needed this one needs the one above it too.
            Some(above) => {
                let below = waits.values_mut().filter(|own| own.1 >= depth);
                below.for_each(|own| own.1 = above);
            }
            None => waits.retain(|_, own| own.1 < depth),
        }
        if depth == 1 {
            waits.clear();
        }
        if is_last {
            self.known.borrow_mut().insert(key, found);
        } else if depth > 1 {
            waits.insert(key, (found, needs.unwrap_or(LIMIT)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Members that each need all the others: `least` gives the least number
    /// that a member reaches.
    struct Circle {
        own: Vec<Option<u32>>,
        once: Once<usize, u32>,
        reads: Cell<usize>,
        keeps: bool,
    }

    impl Circle {
        fn new(own: Vec<Option<u32>>, keeps: bool) -> Self {
            Circle {
                own,
                once: Once::default(),
                reads: Cell::new(0),
                keeps,
            }
        }

        fn of(&self, at: usize) -> Option<u32> {
            let find = || {
                self.reads.set(self.reads.get() + 1);
                let others = (0..self.own.len()).filter(|other| *other != at);
                let found: Vec<u32> = others.filter_map(|other| self.of(other)).collect();
                self.own[at].or(found.first().copied())
            };
            if self.keeps {
                self.once.first(at, find)
            } else {
                self.once.get(at, find)
            }
        }
    }

    #[test]
    fn a_circle_with_no_value_is_read_one_time_for_each_member_at_most() {
        for keeps in [true, false] {
            let circle = Circle::new(vec![None; 40], keeps);
            for at in 0..40 {
                assert_eq!(circle.of(at), None);
            }
            assert!(circle.reads.get() <= 40 * 40, "{}", circle.reads.get());
        }
    }

    #[test]
    fn a_value_goes_to_each_member_of_a_circle() {
        for keeps in [true, false] {
            for place in [0, 20, 39] {
                let mut own = vec![None; 40];
                own[place] = Some(7);
                let circle = Circle::new(own, keeps);
                for at in 0..40 {
                    assert_eq!(circle.of(at), Some(7), "member {at}, the value at {place}");
                }
                assert!(circle.reads.get() <= 40 * 40 * 2, "{}", circle.reads.get());
            }
        }
    }

    #[test]
    fn a_result_that_needed_an_open_one_is_not_the_last_word() {
        let once: Once<&str, u32> = Once::default();
        let early = once.get("a", || {
            assert_eq!(once.get("b", || once.get("a", || Some(1))), None);
            Some(2)
        });
        assert_eq!(early, Some(2));
        assert_eq!(once.get("b", || once.get("a", || Some(1))), Some(2));
    }

    #[test]
    fn a_result_that_stopped_at_a_limit_is_looked_for_again() {
        let once: Once<&str, u32> = Once::default();
        let stopped = once.get("a", || {
            once.stop();
            None
        });
        assert_eq!(stopped, None);
        assert_eq!(once.get("a", || Some(3)), Some(3));
        assert_eq!(once.get("a", || None), Some(3));
    }
}
