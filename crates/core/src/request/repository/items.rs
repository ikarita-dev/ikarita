//! The boxes of the first picture (33j): each folder with several Apps is a
//! frame, with its programs and its libraries.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::StableName;

use super::apps::{App, Apps, Kind};
use super::lines::{LINES, Pair};
use super::{Repository, is_library};
use crate::levels::{folder_name, part_folder};
use crate::request::changed::{Changed, Choice, More, choose};
use crate::request::inside::row;
use crate::request::numbers::count;
use crate::request::{Item, Look};

/// The most programs and the most libraries of one folder.
const PROGRAMS: usize = 8;
pub(in crate::request) const LIBRARIES: usize = 10;

/// True when there are programs and libraries.
fn is_mixed(items: &[Item]) -> bool {
    items.iter().any(is_library) && !items.iter().all(is_library)
}

impl Apps<'_> {
    pub(super) fn items(
        &self,
        before: &BTreeSet<Pair>,
        changed: Option<&Changed>,
        all: bool,
    ) -> (Vec<Item>, Repository) {
        let mut own = Repository::default();
        // A line that is new or gone shows its App too.
        let mut near: BTreeSet<&StableName> = BTreeSet::new();
        for line in &self.first.lines {
            let is_same = !line.removed && before.contains(&(line.from.clone(), line.to.clone()));
            if !is_same && !self.is_between(&line.from, &line.to) {
                near.insert(&line.from);
                // A library does not change because another App asks it: the
                // rows keep their places, and the joined line says it.
                near.extend((!self.is(&line.to, Kind::Library)).then_some(&line.to));
            }
        }
        let is_changed = |app: &App| {
            changed.is_some_and(|own| own.part(&app.part.name) || near.contains(&app.part.name))
        };
        let mut groups: BTreeMap<(&str, Option<&StableName>), [Vec<&App>; 2]> = BTreeMap::new();
        for app in self.all.values().filter(|app| app.is_placed()) {
            let alone = app.group.is_empty().then_some(&app.part.name);
            let group = groups.entry((&app.group, alone)).or_default();
            group[usize::from(app.kind == Kind::Library)].push(app);
        }
        for [programs, libraries] in groups.values_mut() {
            programs
                .sort_by_key(|app| (Reverse(app.weight), Reverse(self.uses(app)), &app.part.name));
            let by = |app: &App| {
                let users = app.users.iter();
                users.filter(|own| self.is(own, Kind::Program)).count()
            };
            libraries
                .sort_by_key(|app| (Reverse(by(app)), Reverse(app.users.len()), &app.part.name));
        }
        let mut order: Vec<_> = groups.into_iter().collect();
        order.sort_by_key(|((group, _), [programs, libraries])| {
            // A library with no folder is beside the program that uses it,
            // when this one has no folder too.
            let beside = match (programs.first(), libraries.first()) {
                (None, Some(app)) if group.is_empty() => self.first_user(app),
                _ => None,
            };
            let weight = programs.first().copied().or(beside).map(|app| app.weight);
            let users = libraries.iter().map(|app| app.users.len()).max();
            let is_last = programs.is_empty() && beside.is_none();
            let name = programs
                .first()
                .copied()
                .or(beside)
                .map(|app| &app.part.name);
            (
                is_last,
                Reverse(weight),
                name,
                programs.is_empty(),
                Reverse(users),
                *group,
            )
        });
        let mut items = Vec::new();
        for ((group, _), kinds) in order {
            let numbers = kinds.each_ref().map(Vec::len);
            let gone = kinds
                .each_ref()
                .map(|own| own.iter().filter(|app| app.removed).count());
            let mut hidden = [More::default(); 2];
            let mut inside = Vec::new();
            for (at, (apps, most)) in kinds.into_iter().zip([PROGRAMS, LIBRARIES]).enumerate() {
                let room = if all || apps.len() <= most + 1 {
                    apps.len()
                } else {
                    most
                };
                let choices: Vec<Choice> = apps
                    .iter()
                    .map(|app| Choice {
                        first: false,
                        changed: is_changed(app),
                    })
                    .collect();
                let numbers: Vec<usize> = (0..apps.len()).collect();
                let (shown, left) = choose(&choices, &numbers, room);
                hidden[at] = More {
                    count: apps.len() - shown.len(),
                    changed: left,
                };
                let apps = apps.iter().enumerate().filter(|(at, _)| shown.contains(at));
                inside.extend(apps.map(|(_, app)| self.item(app, &mut own)));
            }
            if group.is_empty() {
                items.append(&mut inside);
                continue;
            }
            let name = folder_name(group);
            let words = [("program", "programs"), ("library", "libraries")];
            let texts = words.iter().zip(numbers).zip(gone);
            let texts = texts.map(|(((one, many), all), gone)| (all - gone, one, many));
            let texts = texts.filter(|own| own.0 > 0);
            let mut texts: Vec<String> = texts
                .map(|(all, one, many)| count(all, one, many))
                .collect();
            // The quiet frame around many libraries says their number.
            if is_mixed(&inside) && self.libraries_of(&name) > LINES {
                own.libraries
                    .extend(texts.pop().map(|text| (name.clone(), text)));
            }
            if hidden.iter().any(|own| own.count > 0) {
                own.hidden.insert(name.clone(), (hidden[0], hidden[1]));
            }
            items.push(Item {
                look: Look::Frame,
                items: inside,
                ..row(&name, format!("{group}/"), Some(texts.join(" · ")))
            });
        }
        for app in self.all.values().filter(|app| !app.is_placed()) {
            let text = format!("{} · no App uses it", app.part.word);
            own.alone.insert(app.part.name.clone());
            // The row of the list says its folder: several can have one name.
            let name = match part_folder(app.part).join("/") {
                folder if folder.is_empty() => app.part.label.clone(),
                folder => format!("{folder}/"),
            };
            items.push(Item {
                removed: app.removed,
                ..row(&app.part.name, name, Some(text))
            });
        }
        (items, own)
    }

    /// The program with no folder that uses a library and has the most ways in.
    fn first_user<'s>(&'s self, app: &'s App) -> Option<&'s App<'s>> {
        let users = app.users.iter().filter_map(|name| self.all.get(name));
        let users = users.filter(|own| own.kind == Kind::Program && own.group.is_empty());
        users.max_by_key(|own| own.weight)
    }

    fn uses(&self, app: &App) -> usize {
        let lines = self.first.lines.iter();
        lines.filter(|line| line.from == app.part.name).count()
    }

    fn item(&self, app: &App, own: &mut Repository) -> Item {
        let name = &app.part.name;
        let users = match app.users.len() {
            0 => None,
            1 => Some("1 uses it".to_owned()),
            many => Some(format!("{many} use it")),
        };
        let mut lines: Vec<String> = Vec::new();
        if app.kind == Kind::Library {
            lines.extend(app.rows.first().cloned().into_iter().chain(users));
            let text = (!lines.is_empty()).then(|| lines.join(" · "));
            return Item {
                removed: app.removed,
                ..row(name, app.part.label.clone(), text)
            };
        }
        own.kinds.insert(name.clone(), app.part.word.clone());
        own.ways.extend(app.way.map(|way| (name.clone(), way)));
        lines.extend(app.part.description.as_ref().map(|own| own.summary.clone()));
        lines.extend(app.rows.iter().cloned());
        Item {
            look: Look::Large,
            removed: app.removed,
            declares: app.way.is_some() && !app.removed,
            ..row(name, app.part.label.clone(), Some(lines.join("\n")))
        }
    }
}
