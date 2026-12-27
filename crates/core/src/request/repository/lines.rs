//! The lines of the first picture (33j): from the programs to the libraries,
//! and from both to the tables and the services. A program that uses many
//! libraries of one folder has one line to the folder.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Role, StableName};

use super::apps::{Apps, Kind};
use super::is_outside;
use crate::levels::{LevelLine, folder_name};
use crate::request::changed::{Changed, More};
use crate::request::{Item, JOBS, LineLook, all_items};

/// The most lines of one program to the libraries of one folder, and of one
/// folder to one store.
const LINES: usize = 3;

pub(super) type Pair = (StableName, StableName);

#[derive(Default)]
pub(super) struct Found {
    pub lines: BTreeMap<Pair, (LevelLine, LineLook)>,
    pub before: BTreeSet<Pair>,
    pub between: More,
}

fn pair_of(line: &LevelLine) -> Pair {
    (line.from.clone(), line.to.clone())
}

/// One line for several.
fn joined((from, to): &Pair, lines: &[&LevelLine]) -> LevelLine {
    let mut behind: Vec<_> = lines.iter().flat_map(|line| line.behind.clone()).collect();
    behind.sort();
    LevelLine {
        from: from.clone(),
        to: to.clone(),
        removed: false,
        exact: lines.iter().any(|line| line.exact),
        direct: None,
        inside_count: behind.len(),
        behind,
    }
}

impl Apps<'_> {
    /// True for a line from one library to another.
    pub(super) fn is_between(&self, from: &StableName, to: &StableName) -> bool {
        self.is(from, Kind::Library) && self.is(to, Kind::Library)
    }

    /// The frame of an App.
    fn frame(&self, app: &StableName) -> Option<StableName> {
        let group = &self.all.get(app)?.group;
        (!group.is_empty()).then(|| folder_name(group))
    }

    pub(super) fn lines(
        &self,
        items: &[Item],
        before: &BTreeSet<Pair>,
        changed: Option<&Changed>,
    ) -> Found {
        let items = all_items(items);
        let place = |name: &StableName| items.iter().position(|item| item.part == *name);
        let is_drawn = |name: &StableName| !self.is_app(name) || place(name).is_some();
        let is_changed = |line: &&LevelLine| line.removed || !before.contains(&pair_of(line));
        let mut found = Found {
            before: before.clone(),
            ..Found::default()
        };
        for pair in before {
            found.before.extend(self.at_folders(pair));
        }
        // The lines that can be one line, by its ends.
        let mut groups: BTreeMap<Pair, Vec<&LevelLine>> = BTreeMap::new();
        // A line to an App with no box has no drawing: the card and Impact
        // have it (D1097).
        let mut add = |line: &LevelLine, word: Option<String>, quiet: bool| {
            let is_shown = is_drawn(&line.from) && is_drawn(&line.to);
            let look = LineLook {
                word: word.filter(|_| is_shown),
                quiet: quiet || !is_shown,
            };
            found.lines.insert(pair_of(line), (line.clone(), look));
        };
        let mut jobs: BTreeMap<&StableName, usize> = BTreeMap::new();
        let is_job = |line: &LevelLine| {
            let part = self.parts.get(&line.from);
            part.is_some_and(|part| part.role == Role::Job)
        };
        for line in self.first.lines.iter().filter(|line| is_job(line)) {
            *jobs.entry(&line.to).or_default() += 1;
        }
        for line in &self.first.lines {
            let (from, to) = pair_of(line);
            let is_store = self
                .parts
                .get(&to)
                .is_some_and(|part| is_outside(part.role));
            if self.is_between(&from, &to) {
                found.between.count += usize::from(!line.removed);
                found.between.changed += usize::from(changed.is_some() && is_changed(&line));
                add(line, None, true);
            } else if self.is(&from, Kind::Program) && self.is(&to, Kind::Library) {
                let end = self.frame(&to).unwrap_or(to);
                groups.entry((from, end)).or_default().push(line);
            } else if is_store && self.is_app(&from) {
                let end = self.frame(&from).unwrap_or(from);
                groups.entry((end, to)).or_default().push(line);
            } else {
                let word = self.is_app(&from) && self.is_app(&to);
                let is_quiet = is_job(line) && jobs[&line.to] > JOBS;
                add(line, word.then(|| "asks".to_owned()), is_quiet);
            }
        }
        let mut said: BTreeSet<(StableName, String)> = BTreeSet::new();
        let mut one = Vec::new();
        for (pair, mut lines) in groups {
            let to_libraries = self.is(&pair.0, Kind::Program) && !self.is_outside_name(&pair.1);
            let now: Vec<&LevelLine> = lines.iter().copied().filter(|own| !own.removed).collect();
            let far = |line: &&&LevelLine| !is_drawn(&line.from) || !is_drawn(&line.to);
            let is_joined = !now.is_empty() && (now.len() > LINES || lines.iter().any(|l| far(&l)));
            lines.sort_by_key(|line| (place(&line.from), place(&line.to)));
            for line in &lines {
                let word = match to_libraries {
                    true => Some("asks".to_owned()),
                    false => self.word(&[&line.from], &line.to),
                };
                // The same word is one time at each box.
                let end = if to_libraries { &line.from } else { &line.to };
                let word = word.filter(|_| !is_joined);
                let word = word.filter(|word| said.insert((end.clone(), word.clone())));
                add(line, word, is_joined);
            }
            if !is_joined {
                continue;
            }
            let word = if to_libraries {
                let all = self.all.values().filter(|app| !app.removed);
                let all = all.filter(|app| app.kind == Kind::Library);
                let all = all.filter(|app| self.frame(&app.part.name).as_ref() == Some(&pair.1));
                let more = lines.iter().filter(|line| is_changed(line)).count();
                let text = format!("asks {} of {}", now.len(), all.count());
                Some(match more {
                    1.. if changed.is_some() => format!("{text}, {more} changed"),
                    _ => text,
                })
            } else {
                let from: Vec<&StableName> = now.iter().map(|line| &line.from).collect();
                self.word(&from, &pair.1)
            };
            let look = LineLook { word, quiet: false };
            one.push((pair.clone(), (joined(&pair, &now), look)));
        }
        found.lines.extend(one);
        self.add_folder_lines(&mut found);
        found
    }

    /// The pairs of a line with the folder of one of its ends.
    fn at_folders(&self, (from, to): &Pair) -> Vec<Pair> {
        let (a, b) = (self.frame(from), self.frame(to));
        let a = a.map(|folder| (folder, to.clone()));
        a.into_iter()
            .chain(b.map(|folder| (from.clone(), folder)))
            .collect()
    }

    /// A folder has a line for each part outside that its Apps use, or that
    /// uses one: its card names them.
    fn add_folder_lines(&self, found: &mut Found) {
        let mut groups: BTreeMap<Pair, Vec<&LevelLine>> = BTreeMap::new();
        for line in self.first.lines.iter().filter(|line| !line.removed) {
            // The card of a folder does not name its own Apps.
            if self.frame(&line.from) == self.frame(&line.to) {
                continue;
            }
            for pair in self.at_folders(&pair_of(line)) {
                groups.entry(pair).or_default().push(line);
            }
        }
        for (pair, lines) in groups {
            let look = LineLook {
                word: None,
                quiet: true,
            };
            let line = joined(&pair, &lines);
            found.lines.entry(pair).or_insert((line, look));
        }
    }

    fn is_outside_name(&self, name: &StableName) -> bool {
        let part = self.parts.get(name);
        part.is_some_and(|part| is_outside(part.role))
    }
}
