//! What each file of the picture of a folder does, in the words of the
//! first picture (33i).

use ikarita_model::{FactKind, FactName, Role, StableName, Station};

use super::files::{Files, Use};
use super::lines::{Lines, ROWS};
use super::{Inside, tables};
use crate::flow::service_word;
use crate::request::folders::urls;
use crate::request::numbers::{count, line_of};
use crate::request::{Item, Look, all_items};

/// The most rows with a line of the request of their own.
pub(super) const REQUESTS: usize = 4;

/// The words of a file with a route that its reader sees and does not read.
pub(super) const NOT_READ: &str = "URLs are not read";

impl Files<'_> {
    /// The words beside the name of a file or a closed folder.
    pub(super) fn does(&self, at: usize) -> Option<String> {
        if self.is_folder(at) {
            return self.holds(at);
        }
        self.does_itself(at)
    }

    /// The same for the code of a part that has other ones in it.
    pub(super) fn does_itself(&self, at: usize) -> Option<String> {
        let part = self.part(at);
        let runs_in = part.facts.iter().find(|fact| fact.name == FactName::RunsIn);
        let runs_in = runs_in.map(|fact| fact.value.as_str());
        let own = urls(part);
        // The same words as in the first picture.
        let helps = self.helpers.get(&at).filter(|(_, words)| {
            // The table of a model says more.
            let is_model = self.joins && self.own_tables(at).is_some();
            !(is_model && words == "asks the database")
        });
        if let Some((_, words)) = helps {
            let more = self.tables(at).and_then(|own| tables::asks(own, true));
            let more = more.filter(|_| !words.starts_with("asks"));
            let mut words = vec![words.clone()];
            words.extend(more);
            return Some(words.join(" · "));
        }
        // `40 URLs in 9 files` says more than the first address.
        let joins = self.is_go() && self.joins_many(at);
        let mut words: Vec<String> = match own.as_slice() {
            _ if joins => Vec::new(),
            [] => Vec::new(),
            [only] => vec![only.clone()],
            [_, more @ ..] => {
                // The shortest address that the map knows completely:
                // `/comments +23`.
                let paths = own.iter().filter_map(|own| own.split(' ').next_back());
                let paths = paths.filter(|path| !self.joins || !path.contains('…'));
                match paths.min_by_key(|path| (path.len(), *path)) {
                    Some(first) => vec![format!("{first} +{}", more.len())],
                    None => vec![count(own.len(), "URL", "URLs")],
                }
            }
        };
        words.extend(self.names_urls(at).or_else(|| self.has_routes(at)));
        if words.is_empty() {
            words.extend(self.answers_urls(at));
        }
        if words.is_empty() && self.has_unread(at) {
            words.push(NOT_READ.to_owned());
        }
        words.extend(self.commands(at));
        let actions = self.actions(at);
        match actions.as_slice() {
            [] => {}
            [only] => words.push(only.clone()),
            more => words.push(count(more.len(), "action", "actions")),
        }
        if self.work.sign_ins.contains(&part.code.path) {
            words.push("signs in".to_owned());
        }
        for own in self.from(at) {
            let to = self.part(own.to);
            if to.role != Role::Outside {
                continue;
            }
            let word = match service_word(&to.word) {
                Some(word) if word != "calls" && word != "asks" => word.to_owned(),
                _ => format!("asks {}", to.label),
            };
            if !words.contains(&word) {
                words.push(word);
            }
        }
        let table = self.own_tables(at);
        let asked = self.tables(at).filter(|_| !self.is_model(at));
        // `reads and writes rooms` says the table too.
        let is_same = asked
            .zip(table)
            .is_some_and(|(all, own)| all.keys().eq(own.keys()));
        words.extend(self.own_table(at).filter(|_| !is_same));
        // Two numbers of tables on one row have no meaning for a reader.
        let is_many = self.is_python() && table.is_some_and(|own| own.len() > 1);
        words.extend(
            asked
                .filter(|_| !is_many)
                .and_then(|own| tables::asks(own, true)),
        );
        match runs_in {
            Some("browser") if own.is_empty() => words.push("runs in the browser".to_owned()),
            Some("browser") => words.push("browser".to_owned()),
            Some("server") => words.push("on the server".to_owned()),
            _ => {}
        }
        if let Some(tables) = self.work.schemas.get(&part.code.path) {
            words.push(count(*tables, "table", "tables"));
        }
        let mut to = self.from(at).map(|own| self.part(own.to));
        let is_store = to.any(|to| to.role == Role::Data && !to.is_folder_part());
        // A row with a line to the database says it.
        let is_unsaid = self.joins && is_store && self.tables(at).is_none();
        if words.is_empty() && self.asks(at) || is_unsaid {
            words.push("asks the database".to_owned());
        }
        words.truncate(2);
        (!words.is_empty()).then(|| words.join(" · "))
    }

    /// `181 URLs`: a file that only names the routes.
    pub(super) fn names_urls(&self, at: usize) -> Option<String> {
        let part = (!self.index.is_folder(at)).then(|| self.part(at))?;
        let mut facts = part.facts.iter();
        let names = facts.any(|fact| fact.name == FactName::Urls);
        if !names {
            return self.joined_urls(at);
        }
        names.then(|| line_of(part, &[])).flatten()
    }

    /// `has routes`: a file of code with routes, for example the class of a
    /// CakePHP plugin. No reader says how many.
    fn has_routes(&self, at: usize) -> Option<String> {
        let mut found = self.from(at).flat_map(|own| &own.relation.found);
        let runs = self.joins && found.any(|found| found.fact == FactKind::RunsRoute);
        runs.then(|| "has routes".to_owned())
    }

    /// The same for a file outside the folder: it has no line for its
    /// description.
    pub(super) fn does_outside(&self, at: usize) -> Option<String> {
        match self.own_file(at) {
            Some(_) => self.holds_in_all(at),
            None if self.is_go() && self.is_folder(at) => self.holds_in_all(at),
            None => self.does_outside_itself(at),
        }
    }

    /// True for a file in the folder of the pages.
    fn is_page(&self, at: usize) -> bool {
        let mut above = self.index.chains[at].iter();
        above.any(|&at| {
            let is_part = !self.index.is_folder(at);
            is_part && self.part(at).stations.contains(&Station::Page)
        })
    }

    pub(super) fn does_outside_itself(&self, at: usize) -> Option<String> {
        if let Some(urls) = self.names_urls(at) {
            // Its groups are on its card: the box beside the folder is small.
            let short = urls.split_once(',').filter(|_| self.joins);
            return Some(short.map_or(urls.as_str(), |own| own.0).to_owned());
        }
        // A model outside stands for its table; what it asks is on its card.
        if let Some(table) = self.own_table(at).filter(|_| self.joins) {
            return Some(table);
        }
        if self.from(at).any(|own| self.runs(&own)) {
            return self
                .has_routes(at)
                .or_else(|| Some("runs before the routes".to_owned()));
        }
        let does = match self.own_file(at) {
            Some(_) => self.does_itself(at),
            None if self.is_folder(at) => self.holds_in_all(at),
            None => self.does(at),
        };
        let store = || {
            let own = self.package_store(at)?;
            Some(format!("package asks {}", self.label(own.to)))
        };
        let used = || {
            let is_php = self.fills_rows() && !self.is_go();
            let own = self.used_by(at).or_else(|| self.extended_by(at));
            own.filter(|_| is_php)
        };
        does.or_else(store)
            .or_else(|| self.shows(at))
            .or_else(|| self.uses_words(at))
            .or_else(used)
    }

    /// `uses 3 files`: for a file with nothing else to say.
    pub(super) fn uses_words(&self, at: usize) -> Option<String> {
        let used: Vec<usize> = self
            .from(at)
            .filter(|own| self.part(own.to).role == Role::Inside && !self.only_names(own))
            .map(|own| own.to)
            .collect();
        match used.as_slice() {
            [] => None,
            [only] => {
                let end = if self.is_folder(*only) { "/" } else { "" };
                let start = if self.is_inline(*only) { "mod " } else { "" };
                Some(format!("uses {start}{}{end}", self.label(*only)))
            }
            more => Some(format!("uses {}", count(more.len(), "file", "files"))),
        }
    }

    /// True for a file that names a database or a service itself.
    pub(super) fn asks(&self, at: usize) -> bool {
        if self.work.schemas.contains_key(&self.part(at).code.path) {
            return false;
        }
        self.tables(at).is_some()
            || self.from(at).any(|own| {
                let to = self.part(own.to);
                to.role == Role::Outside || to.role == Role::Data && !to.is_folder_part()
            })
    }

    /// The names of the server actions of a file that other files call.
    fn actions(&self, at: usize) -> Vec<String> {
        let near = self.levels.near[at].iter();
        let relations = near.map(|&number| &self.index.map.relations[number]);
        let to = relations.filter(|own| own.to == self.part(at).name);
        let found = to.flat_map(|own| &own.found);
        let mut names: Vec<String> = found
            .filter(|own| own.fact == FactKind::CallsAction)
            .filter_map(|own| own.name.clone())
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// The word on the line of a relation between two files.
    pub(super) fn word(&self, own: &Use) -> Option<&'static str> {
        let any = |fact: FactKind| own.relation.found.iter().any(|found| found.fact == fact);
        if own.relation.found.iter().any(|found| found.fact.is_call()) {
            Some("requests")
        } else if self.runs(own) {
            Some("runs")
        } else if any(FactKind::ShowsPage) {
            Some("shows")
        } else if self.joins && any(FactKind::IncludesTemplate) && !self.is_page(own.to) {
            // A page that shows a component of the server.
            Some("shows")
        } else if any(FactKind::SendsMail) {
            Some("sends e-mails")
        } else if self.asks(own.to) {
            Some("asks")
        } else {
            None
        }
    }
}

/// Where the request comes in: at the code before the routes, else at each
/// file with a URL.
pub(super) fn requests(files: &Files, items: &mut [Item], inside: &mut Inside, lines: &Lines) {
    let runs = |name: &StableName| {
        let mut all = lines.pairs.iter();
        all.any(|((from, _), line)| from == name && line.look.word.as_deref() == Some("runs"))
    };
    let mut is_first = true;
    for item in &mut inside.left {
        item.declares = is_first && runs(&item.part);
        is_first &= !item.declares;
    }
    // The file of the routes in the folder comes before the code that answers.
    let mut is_in = files.own.iter();
    let has_way_in = is_in.any(|&at| files.is_way_in(at));
    let is_way = |item: &Item| {
        let at = files.node(&item.part).filter(|_| files.joins);
        let below = at.map(|at| files.files_of(at, item)).unwrap_or_default();
        let has = |at: usize| files.names_urls(at).or_else(|| files.has_routes(at));
        let has = |at: usize| match has_way_in {
            true => files.is_way_in(at),
            false => !files.is_run(at) && has(at).is_some(),
        };
        item.look == Look::Small && below.into_iter().any(has)
    };
    if is_first && all_items(items).into_iter().any(is_way) {
        mark(items, &is_way);
        return;
    }
    // The short words of a row can have the number of its URLs, and a closed
    // folder answers the ones of its files.
    let answers = |item: &Item| {
        files.node(&item.part).filter(|_| files.joins).map(|at| {
            let all = files.files_of(at, item);
            all.iter().any(|&at| !urls(files.part(at)).is_empty())
        })
    };
    let text = |item: &Item| item.text.as_deref().unwrap_or_default().to_owned();
    let has_urls = |item: &Item| match answers(item) {
        Some(own) => own && item.look == Look::Small,
        None => text(item).contains('/'),
    };
    let all = all_items(items);
    let with = all.into_iter().filter(|item| has_urls(item)).count();
    let most = if files.joins { ROWS } else { REQUESTS };
    if !is_first || with > most {
        return;
    }
    let is_way = |item: &Item| {
        let own = || text(item).split(' ').any(|word| word.starts_with('/'));
        item.look == Look::Small && answers(item).unwrap_or_else(own)
    };
    mark(items, &is_way);
}

/// Gives a line of the request to each item that has one.
fn mark(items: &mut [Item], is_way: &impl Fn(&Item) -> bool) {
    for item in items {
        item.declares = is_way(item);
        mark(&mut item.items, is_way);
    }
}
