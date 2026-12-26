//! The rows of the list "Parts" (12d, D750 to D753): the folders and files
//! that git gives, in the order of the file list of GitHub, with their
//! parts, their reasons and their signs.

use std::collections::{BTreeSet, HashMap};

use ikarita_model::{Part, StableName};

use super::entries::{Entry, EntryKind, Folder, Sign, folders_of};
use super::homes::{Homes, carrier, homes};
use super::sums::{Sum, Why};
use super::words::{HIDDEN, LINK, MAP, MAP_FOLDER, REPOSITORY, keeps_folder, left_word, new_word};
use super::{PartTree, Reason, Row};
use crate::build::CoreMap;

/// Above this number of files with no part, the list counts files in place
/// of their rows (33b, "The page").
const MOST_FILES: usize = 5000;

/// What the rows come from.
pub struct TreeInput<'a> {
    pub now: &'a CoreMap,
    pub before: Option<&'a CoreMap>,
    /// The removed parts, in the order of the change data.
    pub removed: &'a [Part],
    pub entries: &'a [Entry],
    /// True for a page that leaves the computer: with no file that is not
    /// in a commit, except the files that the map names.
    pub leaves: bool,
}

/// The rows of the list "Parts".
#[must_use]
pub fn tree_rows(input: &TreeInput) -> PartTree {
    let here = folders_of(input.entries);
    let now = homes(&input.now.map, &input.now.tree.folders, &here);
    let removed = input
        .before
        .map(|before| homes(&before.map, &before.tree.folders, &here))
        .unwrap_or_default();
    let mut maker = Maker {
        input,
        now,
        removed,
        at: positions(input),
        counted: BTreeSet::new(),
        words: Vec::new(),
        in_files: Vec::new(),
    };
    let mut root = Folder::default();
    for entry in input.entries {
        let named = maker.now.files.contains_key(&entry.path);
        let mut entry = entry.clone();
        if entry.sign == Some(Sign::NotCommitted) {
            if named {
                entry.sign = Some(Sign::New);
            } else if input.leaves {
                continue;
            }
        }
        root.insert(entry);
    }
    maker.sum(&mut root);
    maker.count_files(&root);
    let mut rows = maker.parts(".", None, false);
    rows.extend(maker.items(&root, &[]));
    PartTree {
        words: maker.words,
        rows,
        in_files: maker.in_files,
    }
}

/// The position of each part of now, then of each removed part.
fn positions<'a>(input: &TreeInput<'a>) -> HashMap<&'a StableName, i64> {
    let parts = input.now.map.parts.iter().chain(input.removed);
    (0..)
        .zip(parts)
        .map(|(at, part)| (&part.name, at))
        .collect()
}

struct Maker<'a, 'i> {
    input: &'i TreeInput<'a>,
    now: Homes<'a>,
    removed: Homes<'a>,
    at: HashMap<&'a StableName, i64>,
    /// The folders whose files are a number.
    counted: BTreeSet<String>,
    words: Vec<String>,
    in_files: Vec<StableName>,
}

impl Maker<'_, '_> {
    /// Fills the sum of each folder, from the leaves up.
    fn sum(&self, folder: &mut Folder) {
        let mut sum = Sum {
            has_part: self.now.folders.contains_key(&folder.path),
            ..Sum::default()
        };
        for child in folder.folders.values_mut() {
            self.sum(child);
            sum.add(&child.sum);
        }
        if folder.repository {
            sum.rows = 1;
            sum.reasons.insert(Why::Word(REPOSITORY.to_owned()), 1);
        }
        for (path, entry) in folder.files.values().map(|entry| (&entry.path, entry)) {
            sum.rows += 1;
            match entry.sign {
                Some(Sign::Removed) => {
                    sum.removed += 1;
                    continue;
                }
                Some(Sign::New) => sum.new += 1,
                Some(Sign::NotCommitted) => sum.untracked += 1,
                Some(Sign::Changed) | None => {}
            }
            sum.has_part |= self.now.files.contains_key(path);
            if !keeps_folder(path) {
                *sum.reasons.entry(self.why(entry)).or_default() += 1;
            }
        }
        if !folder.repository {
            folder.sign = if sum.rows == 0 {
                None
            } else if sum.removed == sum.rows {
                Some(Sign::Removed)
            } else if sum.untracked == sum.rows {
                Some(Sign::NotCommitted)
            } else if sum.new + sum.untracked == sum.rows {
                Some(Sign::New)
            } else {
                None
            };
        }
        folder.sum = sum;
    }

    fn why(&self, entry: &Entry) -> Why {
        if entry.kind == EntryKind::Link {
            return Why::Word(LINK.to_owned());
        }
        // No reader gets the files of the committed map (03a).
        if entry.path.starts_with(MAP_FOLDER) {
            return Why::Word(MAP.to_owned());
        }
        match self.input.now.tree.reasons.get(&entry.path) {
            Some(Reason::Left(reason)) => Why::Word(left_word(*reason, &entry.path).to_owned()),
            Some(Reason::Kind(word)) => Why::Word((*word).to_owned()),
            Some(Reason::NotRead(language)) => Why::Word(format!("{language}, not read")),
            Some(Reason::PartOf(part)) => Why::PartOf(part.clone()),
            Some(Reason::Near(part)) => Why::Near(part.clone()),
            None => Why::Word(HIDDEN.to_owned()),
        }
    }

    /// Too many files: a number in place of the files of the deepest
    /// folders, the ones with the most files first, until the list is small
    /// enough: a person looks for a folder from the top. The files of the
    /// root folder, of the parts and with a sign always stay.
    fn count_files(&mut self, root: &Folder) {
        let mut files = 0;
        let mut folders = Vec::new();
        let mut open = vec![root];
        while let Some(folder) = open.pop() {
            if folder.sum.is_third_party() {
                continue;
            }
            let count = self.quiet_files(folder);
            files += count;
            if count > 0 && !folder.path.is_empty() {
                let depth = folder.path.split('/').count();
                folders.push((depth, count, folder.path.clone()));
            }
            open.extend(folder.folders.values());
        }
        folders.sort_by(|a, b| b.cmp(a));
        for (_, count, path) in folders {
            if files <= MOST_FILES {
                return;
            }
            files -= count;
            self.counted.insert(path);
        }
    }

    /// The number of files of the folder itself with no part and no sign.
    fn quiet_files(&self, folder: &Folder) -> usize {
        let quiet =
            |entry: &&Entry| entry.sign.is_none() && !self.now.files.contains_key(&entry.path);
        folder.files.values().filter(quiet).count()
    }

    /// The text of a row: its reason, its sign and its name.
    fn text(&mut self, word: Option<String>, sign: Option<Sign>, name: &str) -> String {
        let sign = sign.map_or("", Sign::text);
        match word {
            Some(word) => {
                let at = self.words.iter().position(|known| *known == word);
                let at = at.unwrap_or_else(|| {
                    self.words.push(word);
                    self.words.len() - 1
                });
                format!("{at}{sign}/{name}")
            }
            None if sign.is_empty() => name.to_owned(),
            None => format!("{sign}/{name}"),
        }
    }

    /// `part of static folder public`. The label `.` of a root package says
    /// nothing, so its App gives the name.
    fn part_of(&self, name: &StableName) -> String {
        let parts = &self.input.now.map.parts;
        let find = |name: &StableName| parts.iter().find(|part| part.name == *name);
        let part = find(name).map(|part| match &part.parent {
            Some(app) if part.label == "." => find(app).unwrap_or(part),
            _ => part,
        });
        part.map_or_else(String::new, |part| {
            format!("part of {} {}", part.word, part.label)
        })
    }

    /// The parts of one row: the part of the row itself, then the others.
    fn parts(&mut self, path: &str, sign: Option<Sign>, file: bool) -> Vec<Row> {
        let list = |homes: &Homes<'_>| {
            let map = if file { &homes.files } else { &homes.folders };
            map.get(path).map_or_else(
                || (None, Vec::new()),
                |parts| {
                    let (first, rest) = carrier(parts, file);
                    let at = |part: &Part| self.at.get(&part.name).copied();
                    (
                        first.and_then(at),
                        rest.into_iter().filter_map(at).collect::<Vec<i64>>(),
                    )
                },
            )
        };
        let (now, mut others) = list(&self.now);
        let first_removed = i64::try_from(self.input.now.map.parts.len()).unwrap_or(i64::MAX);
        let (old, old_others) = list(&self.removed);
        let old: Vec<i64> = old
            .into_iter()
            .chain(old_others)
            .filter(|at| *at >= first_removed)
            .collect();
        if file && let Some(parts) = self.now.files.get(path) {
            self.in_files
                .extend(parts.iter().map(|part| part.name.clone()));
        }
        others.extend(old);
        let mut all: Vec<i64> = now.into_iter().chain(others).collect();
        // A removed row is the row of its removed part.
        if now.is_none() && sign != Some(Sign::Removed) && !all.is_empty() {
            all.insert(0, -1);
        }
        all.into_iter().map(Row::Part).collect()
    }

    /// The items of a folder: its folders, then its files. `names` are the
    /// names of its row: a folder with only one folder is one row with it.
    fn items(&mut self, folder: &Folder, names: &[&str]) -> Vec<Row> {
        let mut rows = Vec::new();
        let is_chain = folder.folders.len() == 1 && folder.files.is_empty();
        for child in folder.folders.values() {
            let name = child.path.rsplit('/').next().unwrap_or(&child.path);
            let mut names = if is_chain { names.to_vec() } else { Vec::new() };
            names.push(name);
            let mut word = if child.sign == Some(Sign::Removed) {
                None
            } else {
                child.sum.reason(&names, |part| self.part_of(part))
            };
            if self.counted.contains(&child.path) {
                let files = self.quiet_files(child);
                let count = format!(
                    "{files} file{} not listed",
                    if files == 1 { "" } else { "s" }
                );
                let word_of = word.filter(|word| !word.is_empty());
                word = Some(word_of.map_or(count.clone(), |word| format!("{word}, {count}")));
            }
            let mut row = vec![Row::File(self.text(word, child.sign, &format!("{name}/")))];
            row.extend(self.parts(&child.path, child.sign, false));
            if !child.sum.is_third_party() {
                row.extend(self.items(child, &names));
            }
            rows.push(Row::Folder(row));
        }
        let counted = self.counted.contains(&folder.path);
        for (name, entry) in &folder.files {
            let parts = self.parts(&entry.path, entry.sign, true);
            if counted && parts.is_empty() && entry.sign.is_none() {
                continue;
            }
            // The page says that a file is of the part above it.
            let has_part = matches!(parts.first(), Some(Row::Part(at)) if *at >= 0);
            let word = match self.why(entry) {
                _ if has_part || entry.sign == Some(Sign::Removed) => None,
                Why::Word(word) => {
                    let stem = name
                        .rsplit_once('.')
                        .map_or(name.as_str(), |(stem, _)| stem);
                    Some(new_word(&word, &[stem]).to_owned())
                }
                Why::PartOf(part) | Why::Near(part) if self.is_above(&part, &entry.path) => None,
                Why::PartOf(part) | Why::Near(part) => Some(self.part_of(&part)),
            };
            let text = self.text(word, entry.sign, name);
            rows.push(Row::File(text));
            rows.extend(parts);
        }
        rows
    }

    /// True when the part has the nearest row with a part above the path.
    fn is_above(&self, part: &StableName, path: &str) -> bool {
        let mut at = path;
        while at != "." {
            at = at.rsplit_once('/').map_or(".", |(folder, _)| folder);
            if let Some(parts) = self.now.folders.get(at)
                && let (Some(first), _) = carrier(parts, false)
            {
                return first.name == *part;
            }
        }
        false
    }
}
