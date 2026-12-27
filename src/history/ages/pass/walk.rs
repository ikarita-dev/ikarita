//! The walk of one part from `HEAD` to the last change of its description,
//! and the count of the commits after it: the rules of `git log -L` and
//! `git rev-list` where only one line of commits is possible.

use super::super::hunks::{Hunk, shift};
use super::super::prepare::{Count, Range};
use super::changes::{Changes, FileChange};

/// How far a walk came.
pub(super) enum Step {
    /// The next commit is in a later block.
    Later,
    /// The rules here do not prove the answer.
    AskGit,
    /// The place of the commit of the last change.
    Change(usize),
}

/// The ranges at one commit.
#[derive(Clone)]
pub(super) struct Walk {
    at: usize,
    ranges: Vec<Range>,
}

/// What one commit does to the ranges, against one parent.
enum Effect {
    /// It changes none of them: their lines in the parent.
    None(Vec<Range>),
    Changed,
    Unclear,
}

impl Walk {
    /// From `HEAD`, the first commit of the list.
    pub fn of(ranges: &[Range]) -> Walk {
        Walk {
            at: 0,
            ranges: ranges.to_vec(),
        }
    }

    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.ranges.iter().map(|range| range.path.as_str())
    }

    /// Goes to the newest commit that changes a range. As `git log -L`: at a
    /// merge, the first parent with the same lines takes them, and no other
    /// parent is read; with no such parent the merge is the change.
    pub fn find_last_change(&mut self, changes: &Changes) -> Step {
        loop {
            if !changes.is_read(self.at) {
                return Step::Later;
            }
            match self.step(changes) {
                Some(true) => {}
                Some(false) => return Step::Change(self.at),
                None => return Step::AskGit,
            }
        }
    }

    /// One commit back: false when this commit changes a range, none when the
    /// rules do not prove it.
    fn step(&mut self, changes: &Changes) -> Option<bool> {
        let parents = &changes.commit(self.at).parents;
        // The first commit is compared with nothing.
        for nth in 0..parents.len().max(1) {
            match self.effect(changes, nth) {
                Effect::None(ranges) => {
                    self.at = changes.place(parents.get(nth)?)?;
                    self.ranges = ranges;
                    return Some(true);
                }
                Effect::Changed => {}
                Effect::Unclear => return None,
            }
        }
        Some(false)
    }

    fn effect(&self, changes: &Changes, parent: usize) -> Effect {
        let mut before = Vec::with_capacity(self.ranges.len());
        let mut changed = false;
        for range in &self.ranges {
            match changes.change(self.at, parent, &range.path) {
                None => before.push(range.clone()),
                Some(FileChange::Added) if !changes.can_rename(self.at, parent) => changed = true,
                Some(FileChange::Added | FileChange::Other) => return Effect::Unclear,
                Some(FileChange::Hunks(hunks)) => match before_hunks(hunks, range) {
                    Effect::None(ranges) => before.extend(ranges),
                    Effect::Changed => changed = true,
                    Effect::Unclear => return Effect::Unclear,
                },
            }
        }
        if changed {
            Effect::Changed
        } else {
            Effect::None(before)
        }
    }
}

/// The range before the hunks. Lines that are only removed, inside the range
/// or at its end, are for git: they are no line of the new file.
fn before_hunks(hunks: &[Hunk], range: &Range) -> Effect {
    let (first, last) = (i64::from(range.first), i64::from(range.last));
    let mut changed = false;
    for hunk in hunks {
        let (start, count) = (hunk.new_start, hunk.new_count);
        if count == 0 && first - 1 <= start && start <= last {
            return Effect::Unclear;
        }
        changed |= count > 0 && start <= last && start + count > first;
    }
    if changed {
        return Effect::Changed;
    }
    let by = shift(hunks, first);
    match (u32::try_from(first + by), u32::try_from(last + by)) {
        (Ok(first), Ok(last)) if first > 0 => Effect::None(vec![Range {
            path: range.path.clone(),
            first,
            last,
        }]),
        _ => Effect::Unclear,
    }
}

/// The number of commits after `end` that change the files, or the span; none
/// when the rules do not prove it.
///
/// As `git rev-list` with its default simplification: at a merge, the first
/// parent with the same files is the only one that git follows. The line that
/// this gives must come to `end`: then each commit of it is after `end`, and
/// git reads the same line. Where two parents count, git answers.
pub(super) fn count(changes: &Changes, count: &Count, end: usize) -> Option<u64> {
    let files = match count {
        Count::Files(files) => files,
        Count::Span(span) => return unchanged(changes, span, end).then_some(0),
    };
    let mut at = 0;
    let mut after = 0;
    while at != end {
        if !changes.is_read(at) {
            return None;
        }
        let parents = &changes.commit(at).parents;
        let same = |nth: &usize| {
            let change = |path: &String| changes.change(at, *nth, path);
            files.iter().all(|path| change(path).is_none())
        };
        let parent = match (0..parents.len()).find(same) {
            Some(nth) => &parents[nth],
            None => {
                after += 1;
                parents.first().filter(|_| parents.len() == 1)?
            }
        };
        at = changes.place(parent)?;
    }
    Some(after)
}

/// True when no commit after `end` changes the span.
fn unchanged(changes: &Changes, span: &Range, end: usize) -> bool {
    let mut walk = Walk::of(std::slice::from_ref(span));
    while walk.at != end {
        if !changes.is_read(walk.at) || walk.step(changes) != Some(true) {
            return false;
        }
    }
    true
}
