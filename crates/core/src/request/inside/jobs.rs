//! The schedules and the queue consumers that start work in an open folder
//! (33i): they ask it, so they are at the left, below the request. Many of
//! one kind are the rows of one frame, with one line to the folder.

use std::collections::BTreeMap;

use ikarita_model::Role;

use super::files::Files;
use super::lines::{Drawn, Lines, add};
use super::row;
use crate::request::numbers::count;
use crate::request::{Item, LineLook, Look, is_group, kind_group};

/// The most jobs of one kind with a box of their own.
const ALONE: usize = 3;
/// The rows of a frame.
const ROWS: usize = 5;

/// The jobs of one kind, each with its relations and their ends.
type Jobs = BTreeMap<usize, Vec<(usize, usize)>>;

impl Files<'_> {
    /// True for a job whose line is the one of `job_lines`.
    pub(super) fn is_job(&self, at: usize) -> bool {
        self.joins && !self.index.is_folder(at) && self.part(at).role == Role::Job
    }

    /// The jobs that start code of the folder, by the word of their kind, each
    /// with its relations.
    fn jobs(&self) -> BTreeMap<&str, Jobs> {
        let mut found: BTreeMap<&str, Jobs> = BTreeMap::new();
        for own in self.uses() {
            if self.is_job(own.from) && self.own.contains(&own.to) {
                let kind = found.entry(&self.part(own.from).word).or_default();
                kind.entry(own.from).or_default().push((own.number, own.to));
            }
        }
        found
    }

    /// The boxes at the left; with each file, also each job.
    pub(super) fn job_items(&self, in_full: bool) -> Vec<Item> {
        let mut items = Vec::new();
        for (word, jobs) in self.jobs() {
            let all: Vec<usize> = jobs.into_keys().collect();
            let own = |&at: &usize, text: Option<&str>| {
                let part = self.part(at);
                row(&part.name, part.label.clone(), text.map(str::to_owned))
            };
            if all.len() <= ALONE {
                items.extend(all.iter().map(|at| own(at, Some(word))));
                continue;
            }
            // `+1 more` takes the place of the row that it hides.
            let is_whole = in_full || all.len() == ROWS + 1;
            let (shown, more) = self.choose(&all, if is_whole { all.len() } else { ROWS });
            let name = kind_group(word);
            let text = count(all.len(), "starts work here", "start work here");
            let mut frame = row(&name, format!("{word}s"), Some(text));
            frame.look = Look::Frame;
            frame.items = shown.iter().map(|at| own(at, None)).collect();
            frame.more = more;
            items.push(frame);
        }
        items
    }

    /// The lines of these boxes: to each row that a job starts, or one from
    /// the frame of many jobs to the folder.
    pub(super) fn job_lines(&self, drawn: &Drawn, found: &mut Lines) {
        let open = self.index.name(self.open);
        let look = |is_said: bool, quiet: bool| LineLook {
            word: is_said.then(|| "starts".to_owned()),
            quiet,
        };
        for (word, jobs) in self.jobs() {
            let frame = Some(kind_group(word)).filter(|name| drawn.contains_key(name));
            let mut is_first = true;
            for (at, uses) in jobs {
                let name = self.index.name(at);
                // A row that `+N more` hides has no box.
                let is_row = drawn.contains_key(name) || frame.is_none();
                for (number, to) in uses {
                    let to = self.drawn(to, drawn).map(|own| own.0);
                    let to = to.unwrap_or_else(|| open.clone());
                    if is_row {
                        let look = look(is_first && frame.is_none(), frame.is_some());
                        add(found, (name.clone(), to), number, look);
                    }
                    if let Some(frame) = &frame {
                        let pair = (frame.clone(), open.clone());
                        add(found, pair, number, look(true, false));
                    }
                    is_first = false;
                }
            }
        }
    }

    /// The jobs that are gone since this map: each one has its box below the
    /// folder in the view Change, also when the others are in one frame.
    pub(super) fn gone_job_lines(&self, now: &Files, drawn: &Drawn, found: &mut Lines) {
        let open = self.index.name(self.open);
        for (at, uses) in self.jobs().into_values().flatten() {
            let name = self.index.name(at);
            for (number, to) in uses.into_iter().filter(|_| now.node(name).is_none()) {
                let to = self.drawn(to, drawn).map(|own| own.0);
                let look = LineLook {
                    word: Some("starts".to_owned()),
                    quiet: false,
                };
                let pair = (name.clone(), to.unwrap_or_else(|| open.clone()));
                add(found, pair, number, look);
            }
        }
    }

    /// A job that is gone has the line to the row of its code, and no second
    /// one to the folder that holds it.
    pub(super) fn one_line_for_jobs(&self, lines: &Lines, cards: &mut Lines) {
        cards.pairs.retain(|(from, _), _| {
            let is_job = self.node(from).is_some_and(|at| self.is_job(at));
            !is_job || !lines.pairs.keys().any(|(own, _)| own == from)
        });
    }
}

/// True for the frame of many jobs: it is no box of a part.
pub(super) fn is_frame(item: &Item) -> bool {
    item.look == Look::Frame && is_group(&item.part)
}
