//! What the files of a folder say together (12d, "The reasons").

use std::collections::BTreeMap;

use ikarita_model::StableName;

use super::words::{CI, EMPTY, HIDDEN, MAP, THIRD_PARTY, UNKNOWN, new_word};

/// The reason of one file, for the count of a folder.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Why {
    Word(String),
    PartOf(StableName),
    /// In the folder of this part, and not known.
    Near(StableName),
}

/// The files at and below a folder, without the removed ones.
#[derive(Clone, Debug, Default)]
pub(super) struct Sum {
    /// The number of files of each reason.
    pub reasons: BTreeMap<Why, usize>,
    /// True when a part has its row at or below the folder.
    pub has_part: bool,
    /// The rows, also of a removed file, and those of each sign.
    pub rows: usize,
    pub new: usize,
    pub untracked: usize,
    pub removed: usize,
}

impl Sum {
    pub fn add(&mut self, other: &Sum) {
        for (why, count) in &other.reasons {
            *self.reasons.entry(why.clone()).or_default() += count;
        }
        self.has_part |= other.has_part;
        self.rows += other.rows;
        self.new += other.new;
        self.untracked += other.untracked;
        self.removed += other.removed;
    }

    /// True for a folder that holds only code of a third party: one closed
    /// row.
    pub fn is_third_party(&self) -> bool {
        let word = Why::Word(THIRD_PARTY.to_owned());
        !self.has_part && self.reasons.len() == 1 && self.reasons.contains_key(&word)
    }

    /// The reason of the folder: the one of most of its files, and a second
    /// one when the first has less than half of them. `None` for a folder
    /// with a box at or below it. What the tool does not know counts only
    /// when nothing else is there. A word that repeats one of `names`, the
    /// names of the row, says another thing or nothing.
    pub fn reason(&self, names: &[&str], part: impl Fn(&StableName) -> String) -> Option<String> {
        if self.has_part {
            return None;
        }
        if self.reasons.is_empty() {
            return Some(EMPTY.to_owned());
        }
        // What a person looks for there (D772).
        let ci = Why::Word(CI.to_owned());
        if names.first() == Some(&".github") && self.reasons.contains_key(&ci) {
            return Some(new_word(CI, names).to_owned());
        }
        let weak = |why: &Why| match why {
            Why::Word(word) => [HIDDEN, UNKNOWN, MAP].contains(&word.as_str()),
            Why::Near(_) => true,
            Why::PartOf(_) => false,
        };
        let mut known: Vec<(&Why, usize)> = self.reasons.iter().map(|(w, n)| (w, *n)).collect();
        if !known.iter().all(|(why, _)| weak(why)) {
            known.retain(|(why, _)| !weak(why));
        }
        // The most files first, then the order of the words.
        known.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        let all: usize = known.iter().map(|(_, count)| count).sum();
        let most = if known[0].1 * 2 >= all { 1 } else { 2 };
        let words = known.iter().take(most).map(|(why, _)| match why {
            Why::Word(word) => new_word(word, names).to_owned(),
            Why::PartOf(name) | Why::Near(name) => part(name),
        });
        let words: Vec<String> = words.filter(|word| !word.is_empty()).collect();
        Some(words.join(", "))
    }
}
