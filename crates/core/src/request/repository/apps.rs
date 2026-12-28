//! What each App of a repository does (33j): how the work comes in, who uses
//! it, and whether it is a program or a library.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Interface, Map, Output, Part, Role, StableName};

use super::tables::Asked;
use crate::build::CoreMap;
use crate::flow::{NOT_READ, first_names, path_of, url_starts};
use crate::levels::{Level, folder_name, part_folder};
use crate::request::app_of;
use crate::request::numbers::count;

/// The letters of one row of a program, and the most rows.
const ROOM: usize = 42;
const ROWS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Program,
    Library,
    /// No App uses it, and it uses nothing.
    Alone,
}

pub(super) struct App<'a> {
    pub part: &'a Part,
    pub kind: Kind,
    pub removed: bool,
    /// The folder above its own folder; empty for the root folder.
    pub group: String,
    /// `78 URLs · /about, /crate …`.
    pub rows: Vec<String>,
    pub way: Option<&'static str>,
    pub users: BTreeSet<&'a StableName>,
    pub weight: usize,
}

pub(super) struct Apps<'a> {
    pub first: &'a Level,
    pub all: BTreeMap<&'a StableName, App<'a>>,
    pub parts: BTreeMap<&'a StableName, &'a Part>,
    pub asked: Asked<'a>,
}

/// The ways into one App.
#[derive(Default)]
struct Ways<'a> {
    urls: BTreeSet<&'a str>,
    /// The URL of each page, or the path of a template.
    pages: BTreeSet<&'a str>,
    jobs: BTreeSet<&'a str>,
    commands: BTreeSet<&'a str>,
    tools: BTreeSet<&'a str>,
    answers: bool,
}

impl<'a> Ways<'a> {
    fn add(&mut self, part: &'a Part) {
        for own in &part.entry_points {
            let label = own.label.as_str();
            match own.interface {
                Interface::Rest => self.urls.insert(path_of(label)),
                // The function of a Worker that answers each request.
                Interface::Worker if label == "fetch" => {
                    self.answers = true;
                    false
                }
                Interface::Worker => self.jobs.insert(label),
                Interface::Cli => self.commands.insert(label),
                Interface::Mcp | Interface::Utcp => self
                    .tools
                    .insert(label.strip_prefix("tool ").unwrap_or(label)),
                Interface::Desktop => false,
            };
        }
        let pages = part.pages.iter().map(|page| page.label.as_str());
        self.pages.extend(pages);
    }

    fn word(&self) -> Option<&'static str> {
        let has_request = [&self.urls, &self.pages, &self.tools];
        match () {
            () if self.answers || has_request.iter().any(|own| !own.is_empty()) => Some("request"),
            () if !self.commands.is_empty() => Some("command"),
            () => (!self.jobs.is_empty()).then_some("job"),
        }
    }

    fn rows(&self, has_gap: bool) -> Vec<String> {
        // `atuin search` is the command `search`.
        let sub: BTreeSet<&str> = self
            .commands
            .iter()
            .filter_map(|own| own.split(' ').nth(1))
            .collect();
        let commands = if sub.is_empty() { &self.commands } else { &sub };
        // A template has no URL: the row of the URLs says how it is reached.
        let in_pages = self.pages.iter().filter(|page| page.starts_with('/'));
        let in_pages: BTreeSet<&str> = in_pages.copied().collect();
        let rows = [
            (self.urls.len(), "URL", "URLs", &self.urls),
            (self.pages.len(), "page", "pages", &in_pages),
            (self.jobs.len(), "job", "jobs", &self.jobs),
            (self.commands.len(), "command", "commands", commands),
            (self.tools.len(), "tool", "tools", &self.tools),
        ];
        let rows = rows.into_iter().filter(|own| own.0 > 0);
        let rows = rows.map(|(number, one, many, names)| {
            let number = count(number, one, many);
            let room = ROOM.saturating_sub(number.chars().count() + 3);
            let names = match one {
                "URL" if has_gap => Some(NOT_READ.to_owned()),
                "URL" => url_starts(names, room),
                // `…` stands for the pages with no URL too.
                "page" if names.len() < self.pages.len() => {
                    let names = url_starts(names, room.saturating_sub(2));
                    names.map(|own| format!("{} …", own.trim_end_matches(" …")))
                }
                "page" => url_starts(names, room),
                _ => first_names(names, room),
            };
            match names {
                Some(names) => format!("{number} · {names}"),
                None => number,
            }
        });
        rows.take(ROWS).collect()
    }
}

impl<'a> Apps<'a> {
    pub(super) fn new(now: &'a CoreMap, before: Option<&'a Map>, first: &'a Level) -> Self {
        let mut parts: BTreeMap<&StableName, &Part> = BTreeMap::new();
        for map in before.into_iter().chain([&now.map]) {
            for own in map.parts.iter().filter(|part| part.parent.is_none()) {
                parts.insert(&own.name, own);
            }
        }
        let mut ways: BTreeMap<&StableName, Ways> = BTreeMap::new();
        for part in &now.map.parts {
            if (!part.entry_points.is_empty() || !part.pages.is_empty())
                && let Some(app) = app_of(&now.map, &part.name)
            {
                ways.entry(&app.name).or_default().add(part);
            }
        }
        let is_app = |name: &StableName| parts.get(name).is_some_and(|own| own.role == Role::App);
        let (mut users, mut busy) = (
            BTreeMap::<&StableName, BTreeSet<&StableName>>::new(),
            BTreeSet::new(),
        );
        for line in &first.lines {
            if is_app(&line.from) && is_app(&line.to) && !line.removed {
                users.entry(&line.to).or_default().insert(&line.from);
            }
            busy.extend([&line.from, &line.to]);
        }
        let gaps = now
            .flows
            .iter()
            .filter(|own| own.summary.contains(NOT_READ));
        let gaps: BTreeSet<&StableName> = gaps.map(|own| &own.app).collect();
        let mut all = BTreeMap::new();
        for item in &first.boxes {
            let Some(part) = parts.get(&item.part).filter(|own| own.role == Role::App) else {
                continue;
            };
            let users = users.remove(&part.name).unwrap_or_default();
            let ways = ways.remove(&part.name).unwrap_or_default();
            let rows = ways.rows(gaps.contains(&part.name));
            let is_only = part.outputs == [Output::Library];
            let kind = if rows.is_empty() && ways.word().is_none() && !busy.contains(&part.name) {
                Kind::Alone
            } else if match ways.word().is_none() {
                true => users.is_empty() && runs(part),
                // A library with URLs is a part of the App that uses it.
                false => !is_only || users.is_empty(),
            } {
                Kind::Program
            } else {
                Kind::Library
            };
            let folder = part_folder(part);
            let weight = 3 * ways.urls.len()
                + 2 * ways.pages.len()
                + ways.jobs.len()
                + ways.commands.len()
                + ways.tools.len();
            let app = App {
                part,
                kind,
                removed: item.removed,
                group: folder[..folder.len().saturating_sub(1)].join("/"),
                way: ways.word(),
                rows,
                users,
                weight,
            };
            all.insert(&part.name, app);
        }
        // An App that only libraries name, for example their tests, still runs.
        let programs = all.values().filter(|own: &&App| own.kind == Kind::Program);
        let programs: BTreeSet<&StableName> = programs.map(|own| &own.part.name).collect();
        for app in all.values_mut().filter(|own| own.kind == Kind::Library) {
            if is_product(app.part) && app.users.is_disjoint(&programs) {
                app.kind = Kind::Program;
            }
        }
        // A folder with one App has no frame.
        let mut sizes: BTreeMap<String, usize> = BTreeMap::new();
        for app in all.values().filter(|own| own.is_placed() && !own.removed) {
            *sizes.entry(app.group.clone()).or_default() += 1;
        }
        for app in all.values_mut() {
            if sizes.get(&app.group).is_none_or(|size| *size < 2) {
                app.group.clear();
            }
        }
        let asked = Asked::new(now, &all, &parts, first);
        Apps {
            first,
            all,
            parts,
            asked,
        }
    }

    pub(super) fn is_app(&self, name: &StableName) -> bool {
        self.all.contains_key(name)
    }

    pub(super) fn is(&self, name: &StableName, kind: Kind) -> bool {
        self.all.get(name).is_some_and(|own| own.kind == kind)
    }

    /// The Apps of each folder with a frame.
    pub(super) fn folders(&self) -> BTreeMap<StableName, Vec<StableName>> {
        let mut found: BTreeMap<StableName, Vec<StableName>> = BTreeMap::new();
        for app in self.all.values().filter(|app| app.is_placed()) {
            if !app.group.is_empty() {
                let own = found.entry(folder_name(&app.group)).or_default();
                own.push(app.part.name.clone());
            }
        }
        found
    }

    /// The programs and the libraries that use each part outside. The ones of a
    /// removed line count only when there is no other one.
    pub(super) fn users_below(&self) -> BTreeMap<StableName, [usize; 2]> {
        let mut found: BTreeMap<StableName, [usize; 2]> = BTreeMap::new();
        for removed in [false, true] {
            let known: BTreeSet<StableName> = found.keys().cloned().collect();
            let lines = self.first.lines.iter();
            for line in lines.filter(|line| line.removed == removed) {
                let has_app = self.is_app(&line.from) && !self.is_app(&line.to);
                if has_app && !known.contains(&line.to) {
                    let own = found.entry(line.to.clone()).or_default();
                    own[usize::from(self.is(&line.from, Kind::Library))] += 1;
                }
            }
        }
        found
    }

    /// True when the picture says more than the boxes of the folders: a
    /// program uses another App, a table or a service.
    pub(super) fn has_picture(&self) -> bool {
        let mut lines = self.first.lines.iter().filter(|line| !line.removed);
        self.all.values().filter(|own| !own.removed).count() > 1
            && lines.any(|line| self.is(&line.from, Kind::Program))
    }
}

impl App<'_> {
    pub(super) fn is_placed(&self) -> bool {
        self.kind != Kind::Alone
    }
}

/// True for an App that a person opens. A mobile app has no program that a
/// computer starts by itself.
fn is_product(part: &Part) -> bool {
    let own = [Output::Website, Output::DesktopApp];
    part.word.ends_with(" app") || own.iter().any(|own| part.outputs.contains(own))
}

/// True for an App that a person or a computer starts. An App with no known
/// output (a Go module with only packages) is not one.
fn runs(part: &Part) -> bool {
    is_product(part) || part.outputs.iter().any(|own| *own != Output::Library)
}

#[cfg(test)]
mod tests;
