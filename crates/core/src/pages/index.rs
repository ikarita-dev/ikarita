//! The index of one level for its pages: each line by its pair, the
//! lines of each box, and the outside boxes. It is made one time, so the
//! pages of a level take a time linear in its size.

use std::collections::{HashMap, HashSet};

use ikarita_model::StableName;

use crate::levels::{Level, LevelLine};

/// The lines of now and the outside boxes of now of one level.
pub(crate) struct LevelIndex<'a> {
    lines: HashMap<(&'a StableName, &'a StableName), &'a LevelLine>,
    /// The lines of now from or to each box, in the order of the lines.
    of_box: HashMap<&'a StableName, Vec<&'a LevelLine>>,
    outside: HashSet<&'a StableName>,
}

impl<'a> LevelIndex<'a> {
    pub(crate) fn new(level: &'a Level) -> Self {
        let mut lines = HashMap::new();
        let mut of_box: HashMap<&StableName, Vec<&LevelLine>> = HashMap::new();
        for line in level.lines_of_now() {
            lines.insert((&line.from, &line.to), line);
            of_box.entry(&line.from).or_default().push(line);
            of_box.entry(&line.to).or_default().push(line);
        }
        let outside = level
            .boxes_of_now()
            .filter(|item| item.band.is_outside())
            .map(|item| &item.part)
            .collect();
        LevelIndex {
            lines,
            of_box,
            outside,
        }
    }

    /// The line of now from `from` to `to`.
    pub(crate) fn line(&self, from: &StableName, to: &StableName) -> Option<&'a LevelLine> {
        self.lines.get(&(from, to)).copied()
    }

    /// The lines of now from or to the box, by `from`, then `to`.
    pub(crate) fn lines_of(&self, part: &StableName) -> &[&'a LevelLine] {
        self.of_box.get(part).map_or(&[], Vec::as_slice)
    }

    /// True for an outside box of now of the level.
    pub(crate) fn is_outside(&self, part: &StableName) -> bool {
        self.outside.contains(part)
    }
}
