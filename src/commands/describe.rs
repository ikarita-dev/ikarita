//! `<name> describe` (29b, D521): writes, removes, lists, imports and prunes the entries of the description files. It never changes a code file and writes no page of the map: the hook does that at the commit.

use std::io::Read as _;

use ikarita_core::entry_text;
use ikarita_model::Part;
use serde::Serialize;

use super::Run;
use crate::cli::args::{Act, Describe};
use crate::description_file::{Homes, Moment, NotFound, Working, by_rule, find, label_of, person};
use crate::errors::{ErrorMessage, read_failed};
use crate::history::time::utc_time;
use crate::history::{AgeState, History};
use crate::messages::{
    describe_ambiguous, describe_bad_by, describe_bad_text, describe_by_missing,
    describe_import_skipped, describe_prune_unread, describe_unknown_part, describe_words,
};
use crate::output::{Warning, json_document};
use crate::repository::Repository;
use crate::shown::shown;

/// The most bytes that the command reads from standard input.
const READ: u64 = 1 << 20;

/// One entry in the result.
#[derive(Clone, Debug, Serialize)]
struct Item {
    part: String,
    label: String,
    file: String,
    by: Option<String>,
    at: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DescribeResult<'a> {
    /// True when a file changed.
    written: bool,
    dry_run: bool,
    /// The file of the entry of one part.
    file: Option<&'a str>,
    /// Each entry that the command wrote or removed.
    #[serde(skip_serializing_if = "Option::is_none")]
    entries: Option<&'a [Item]>,
    /// Each entry whose code changed after its text (`--stale`).
    #[serde(skip_serializing_if = "Option::is_none")]
    stale: Option<&'a [Item]>,
    warnings: &'a [Warning],
}

/// Runs `describe`. `terminal` is true when a person is at the terminal.
/// Gives the exit code.
///
/// # Errors
///
/// `describe-unknown-part`, `describe-ambiguous`, `describe-bad-text`,
/// `describe-by-missing`, `describe-bad-by`, `descriptions-bad`,
/// `describe-prune-unread`, `write-failed`, and the errors of `map`.
pub fn describe(run: &mut Run, options: &Describe, terminal: bool) -> Result<i32, ErrorMessage> {
    // The words first: a wrong one needs no map.
    if let Some(rule) = options.by.as_deref().and_then(by_rule) {
        return Err(describe_bad_by(rule));
    }
    if options.act == Act::Write && options.by.is_none() && !terminal {
        return Err(describe_by_missing());
    }
    let text = match (&options.text, options.act) {
        (Some(text), Act::Write) => {
            let text = if text == "-" {
                read_input()?
            } else {
                text.clone()
            };
            entry_text(&text).map_err(describe_bad_text)?
        }
        _ => String::new(),
    };
    let repository = Repository::open(run.folder, run.env)?;
    let mut working = Working::read(&repository, run.var("PATH").cloned())?;
    for note in std::mem::take(&mut working.notes) {
        run.output.note(note);
    }
    let map = working.made.map.clone();
    let homes = Homes::of(&map);
    if options.act == Act::Prune {
        let orphans = working.all.orphans(&map).into_iter();
        let names = orphans.map(|(name, _)| name).collect();
        if let Some(stop) = describe_prune_unread(&working.made.unread, names) {
            return Err(stop);
        }
    }
    // The text of a part that is not on the map goes by its stable name.
    let orphan = match (options.act, &options.part) {
        (Act::Remove, Some(name)) => working
            .all
            .orphans(&map)
            .into_iter()
            .find(|(orphan, _)| orphan == name),
        _ => None,
    };
    let part = match &options.part {
        Some(_) if orphan.is_some() => None,
        Some(name) => Some(find(&map, name).map_err(|error| match error {
            NotFound::Unknown => describe_unknown_part(name),
            NotFound::Ambiguous(names) => describe_ambiguous(name, &names),
        })?),
        None => None,
    };
    let (items, line) = match (options.act, part, orphan) {
        (_, _, Some((name, file))) => {
            let line = describe_words::removed(&name, Some(&file));
            (vec![removed(&mut working, name, file)], line)
        }
        (Act::Write, Some(part), None) => {
            let by = match &options.by {
                Some(by) => by.clone(),
                None => person(repository.git(), &repository.root),
            };
            let when = Moment::now(repository.git(), &repository.root)?;
            let code = working.hashes(&[part])?.remove(0);
            let changed = working.put(part, &text, code, (&by, &when));
            let items = if changed {
                items_of(&working, &homes, &[part])
            } else {
                Vec::new()
            };
            let file = homes.file(part.name.as_str()).unwrap_or_default();
            (
                items,
                describe_words::wrote(&label_of(part, &repository.root), file, changed),
            )
        }
        (Act::Remove, Some(part), None) => {
            let items = items_of(&working, &homes, &[part]);
            working.all.remove(part.name.as_str());
            let file = items.first().map(|item| item.file.as_str());
            let line = describe_words::removed(&label_of(part, &repository.root), file);
            (items, line)
        }
        (Act::Import, _, None) => import(run, &repository, &mut working, &homes)?,
        (Act::Prune, _, None) => {
            let items: Vec<Item> = working
                .all
                .orphans(&map)
                .into_iter()
                .map(|(name, file)| removed(&mut working, name, file))
                .collect();
            let line = describe_words::pruned(items.len());
            (items, line)
        }
        (Act::Stale | Act::Write | Act::Remove, _, None) => {
            let old = |part: &Part| {
                let (_, entry) = working.all.entry(part.name.as_str(), &homes)?;
                entry.entry.code.clone()
            };
            let written: Vec<&Part> = map.parts.iter().filter(|p| old(p).is_some()).collect();
            let now = working.hashes(&written)?;
            let stale: Vec<&Part> = written
                .into_iter()
                .zip(now)
                .filter(|(part, now)| old(part).as_ref() != Some(now))
                .map(|(part, _)| part)
                .collect();
            let items = items_of(&working, &homes, &stale);
            let line = describe_words::stale(items.len());
            (items, line)
        }
    };
    let changed = !working.changes().is_empty();
    if changed && !options.dry_run {
        working.write()?;
    }
    let file = part.and_then(|part| homes.file(part.name.as_str()));
    let written: Vec<String> = working
        .changes()
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    let line = if repository.ignored(&written)?.is_empty() {
        line
    } else {
        describe_words::only_here(&line)
    };
    print(run, options, (&items, &line, file), changed);
    Ok(0)
}

/// The result as text or as one JSON document.
fn print(
    run: &mut Run,
    options: &Describe,
    (items, line, file): (&[Item], &str, Option<&str>),
    changed: bool,
) {
    let stale = options.act == Act::Stale;
    if options.json {
        let result = DescribeResult {
            written: changed && !options.dry_run,
            dry_run: options.dry_run,
            file,
            entries: (!stale).then_some(items),
            stale: stale.then_some(items),
            warnings: run.output.warnings(),
        };
        let text = json_document("describe", &result);
        run.output.result(&text);
        return;
    }
    let mut text = String::new();
    if !matches!(options.act, Act::Write | Act::Remove) {
        for item in items {
            text.push_str(&describe_words::item(
                (&shown(&item.part), &item.file),
                (item.by.as_deref(), item.at.as_deref()),
            ));
        }
    }
    if options.dry_run {
        text.push_str(describe_words::NOTHING_WRITTEN);
    }
    text.push_str(line);
    text.push('\n');
    run.output.result(&text);
}

/// Removes the entry of a stable name, for the result.
fn removed(working: &mut Working, name: String, file: String) -> Item {
    let old = working.all.remove(&name).map(|old| old.entry);
    Item {
        label: name.clone(),
        part: name,
        file,
        by: old.as_ref().and_then(|old| old.by.clone()),
        at: old.and_then(|old| old.at),
    }
}

/// The entries of parts, for the result.
fn items_of(working: &Working, homes: &Homes, parts: &[&Part]) -> Vec<Item> {
    parts
        .iter()
        .filter_map(|part| {
            let (file, entry) = working.all.entry(part.name.as_str(), homes)?;
            Some(Item {
                part: part.name.as_str().to_owned(),
                label: part.label.clone(),
                file: file.to_owned(),
                by: entry.entry.by.clone(),
                at: entry.entry.at.clone(),
            })
        })
        .collect()
}

/// `--import`: an entry for each part with a doc comment and no entry,
/// with the time of the commit that last changed the comment (the age of
/// 13b), or now.
fn import(
    run: &mut Run,
    repository: &Repository,
    working: &mut Working,
    homes: &Homes,
) -> Result<(Vec<Item>, String), ErrorMessage> {
    // Only the doc comment gives the time, not the text of a manifest.
    let mut comments = working.made.map.clone();
    comments.parts.retain(|part| {
        working.all.entry(part.name.as_str(), homes).is_none()
            && part
                .description
                .as_ref()
                .is_some_and(|text| text.doc_comment.is_some())
    });
    for part in &mut comments.parts {
        if let Some(text) = &mut part.description {
            text.manifest_description = None;
        }
    }
    let history = History::new(repository, run.env, run.version)?;
    let ages = history.ages(&comments, &history.uncommitted()?).all();
    let now = Moment::now(repository.git(), &repository.root)?;
    let mut done = Vec::new();
    // The code with its comment has the hash of the code without it.
    let hashes = working.hashes(&comments.parts.iter().collect::<Vec<_>>())?;
    for (part, code) in comments.parts.iter().zip(hashes) {
        let Some(comment) = part
            .description
            .as_ref()
            .and_then(|text| text.doc_comment.as_ref())
        else {
            continue;
        };
        let text = match entry_text(&comment.text) {
            Ok(text) => text,
            Err(rule) => {
                run.output
                    .note(describe_import_skipped(part.name.as_str(), rule));
                continue;
            }
        };
        // The commit of the comment, else the moment of the import.
        let age = ages
            .iter()
            .find(|age| age.part == part.name && age.state == AgeState::Committed);
        let when = match age.and_then(|age| Some((age.time?, age.commit.clone()?))) {
            Some((time, commit)) => Moment {
                at: utc_time(time),
                commit: Some(commit),
            },
            None => now.clone(),
        };
        working.put(part, &text, code, ("unknown", &when));
        done.push(part);
    }
    let items = items_of(working, homes, &done);
    let line = describe_words::imported(items.len());
    Ok((items, line))
}

/// The text of standard input.
fn read_input() -> Result<String, ErrorMessage> {
    let mut text = String::new();
    std::io::stdin()
        .take(READ)
        .read_to_string(&mut text)
        .map_err(|error| read_failed("standard input", &error.to_string()))?;
    Ok(text)
}
