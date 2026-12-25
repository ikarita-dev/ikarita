//! What a request can reach from its handler (33e): the functions, and the
//! tables and the templates of each one.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};

use ikarita_model::sql::{self, Schema};
use ikarita_model::{NotLookedFor, Place, StepFact, Stop, TableAccess, TableFact};

use super::gorm::{self, Gorm};
use super::handlers::{Answer, Unit};
use super::outline::{At, Call, Step};
use super::templates::{Files, Templates};
use super::values::{Value, Values};
use super::{OPEN_TABLE, OPEN_TEMPLATE, RequestFacts, entry};

mod kept;

pub(super) struct Reach<'r, 'i, 'a> {
    pub values: &'r Values<'i, 'a>,
    pub files: &'r Files<'r>,
    pub templates: &'r Templates<'r>,
    pub schema: OnceCell<Schema>,
    pub migrated: OnceCell<HashSet<usize>>,
}

/// What one function reaches itself.
#[derive(Default)]
struct Own {
    units: BTreeMap<Unit, bool>,
    tables: BTreeMap<(String, TableAccess, Place), bool>,
    entries: BTreeSet<(&'static str, Place)>,
    pages: BTreeMap<String, bool>,
}

impl Reach<'_, '_, '_> {
    /// The place of a function on the path of a request: the template of
    /// a function that templ wrote.
    pub(super) fn stop(&self, unit: Unit) -> Stop {
        let path = self.values.index.path_of(unit.function);
        if let Some(own) = path.strip_suffix("_templ.go") {
            let template = format!("{own}.templ");
            if self.files.all.contains(template.as_str()) {
                return Stop::file(&template);
            }
        }
        let item = self.values.index.functions[unit.function].item;
        let closure = unit.closure.and_then(|own| item.closures.get(own as usize));
        match closure {
            Some(closure) => Stop::member(path, &format!("closure at line {}", closure.line)),
            None => Stop::member(path, &self.values.index.member_name(unit.function)),
        }
    }

    /// Follows the handlers to each function that a request can reach. It
    /// gives the templates.
    pub(super) fn reach(&self, answers: Vec<Answer>, facts: &mut RequestFacts) -> BTreeSet<String> {
        let mut steps: BTreeSet<StepFact> = BTreeSet::new();
        let mut tables: BTreeMap<(Stop, String, TableAccess, Place), bool> = BTreeMap::new();
        let mut entries = BTreeSet::new();
        let mut pages = BTreeSet::new();
        let mut seen: HashSet<Unit> = HashSet::new();
        let mut front = Vec::new();
        let mut step = |from: &Stop, to: Stop, sure: bool| {
            if *from != to {
                steps.insert(StepFact {
                    from: from.clone(),
                    to,
                    sure,
                });
            }
        };
        for answer in answers {
            let from = self.stop(answer.unit);
            for around in &answer.around {
                step(&from, self.stop(*around), true);
                front.push(*around);
            }
            front.push(answer.unit);
        }
        while let Some(unit) = front.pop() {
            if !seen.insert(unit) {
                continue;
            }
            let from = self.stop(unit);
            let own = self.follow(unit);
            for (to, sure) in own.units {
                let to_stop = self.stop(to);
                if to_stop.member.is_none() {
                    pages.insert(to_stop.path.clone());
                }
                step(&from, to_stop, sure);
                front.push(to);
            }
            for (page, sure) in own.pages {
                step(&from, Stop::file(&page), sure);
                pages.insert(page);
            }
            for ((table, access, place), sure) in own.tables {
                *tables
                    .entry((from.clone(), table, access, place))
                    .or_default() |= sure;
            }
            entries.extend(own.entries);
        }
        facts.steps.extend(steps);
        let tables = tables.into_iter();
        facts.tables = tables
            .map(|((from, table, access, place), sure)| TableFact {
                from,
                table,
                access,
                sure,
                place,
            })
            .collect();
        let entries = entries.into_iter();
        let entries: Vec<NotLookedFor> = entries.map(|(text, own)| entry(text, own)).collect();
        facts.entries.extend(entries);
        pages
    }

    fn follow(&self, unit: Unit) -> Own {
        let function = unit.function;
        let item = self.values.index.functions[function].item;
        let mut own = Own::default();
        let range = match unit.closure.and_then(|own| item.closures.get(own as usize)) {
            Some(closure) => closure.from..closure.to,
            None => 0..At::try_from(item.steps.len()).unwrap_or(At::MAX),
        };
        // The texts that are a part of a longer one.
        let mut parts: HashSet<At> = HashSet::new();
        for at in range.clone() {
            match &item.steps[at as usize] {
                Step::Sum(own, _) => parts.extend(own.iter().flatten()),
                Step::Call(call) if self.is_format(function, call) => {
                    parts.extend(call.args.iter().flatten());
                }
                _ => {}
            }
        }
        // `return s.save`: the caller can run it.
        let closures = item.closures.iter().filter(|own| range.contains(&own.from));
        let gives = closures.flat_map(|own| &own.gives);
        for at in gives.chain(item.gives.iter().filter(|_| unit.closure.is_none())) {
            self.runs(unit, *at, &mut own);
        }
        for at in range {
            let step = &item.steps[at as usize];
            match step {
                Step::Call(call) => {
                    self.runs(unit, call.callee, &mut own);
                    for arg in call.args.iter().flatten() {
                        self.runs(unit, *arg, &mut own);
                    }
                    self.call(function, call, &mut own);
                    if self.is_format(function, call) && !parts.contains(&at) {
                        self.sql(function, at, call.line, &mut own);
                    }
                }
                Step::Make(_, fields) => {
                    for (_, value) in fields {
                        self.runs(unit, *value, &mut own);
                    }
                }
                Step::Set(_, value) => self.runs(unit, *value, &mut own),
                Step::Text(_, line) | Step::Sum(_, line) if !parts.contains(&at) => {
                    self.sql(function, at, *line, &mut own);
                }
                Step::Name(_) | Step::Select(..) if !parts.contains(&at) => {
                    if let Some((global, at)) = self.values.global(function, at) {
                        self.kept(global, at, &mut own);
                        if let Some((at, line)) = self.first_text(global, at) {
                            self.sql(global, at, line, &mut own);
                        }
                    }
                }
                _ => {}
            }
        }
        own
    }

    /// The text of a variable of a package, with its line.
    fn first_text(&self, function: usize, at: At) -> Option<(At, u32)> {
        match self.values.index.step(function, at)? {
            Step::Text(_, line) | Step::Sum(_, line) => Some((at, *line)),
            Step::Call(call) => Some((at, call.line)),
            Step::Variable(own) => own.iter().find_map(|own| self.first_text(function, *own)),
            _ => None,
        }
    }

    fn is_format(&self, function: usize, call: &Call) -> bool {
        matches!(self.values.value(function, call.callee), Value::LibItem(path, name)
            if &*path == "fmt" && &*name == "Sprintf")
    }

    /// The functions that a value runs, or that a function gives to
    /// another one.
    fn runs(&self, unit: Unit, at: At, own: &mut Own) {
        // `get := s.fresh`, then `get = s.stored`: each value can run.
        let mut front = vec![at];
        let mut seen = HashSet::new();
        while let Some(at) = front.pop() {
            match self.values.index.step(unit.function, at) {
                Some(Step::Variable(values)) if seen.insert(at) => front.extend(values),
                Some(Step::Variable(_)) => {}
                _ => self.run(unit, at, own),
            }
        }
    }

    fn run(&self, unit: Unit, at: At, own: &mut Own) {
        let value = self.values.value(unit.function, at);
        if let Value::Closure(function, closure) = value {
            // The code of a function literal belongs to its function.
            if function != unit.function {
                let to = Unit {
                    function,
                    closure: Some(closure),
                };
                own.units.insert(to, true);
            }
            return;
        }
        for (function, sure) in self.values.functions(&value) {
            let to = Unit {
                function,
                closure: None,
            };
            *own.units.entry(to).or_default() |= sure;
        }
    }

    fn migrated(&self) -> &HashSet<usize> {
        self.migrated.get_or_init(|| gorm::migrated(self.values))
    }

    fn call(&self, function: usize, call: &Call, own: &mut Own) {
        let place = || Place::line(self.values.index.path_of(function), call.line);
        if matches!(
            self.values.value(function, call.callee),
            Value::LibMethod(..)
        ) {
            match gorm::used(self.values, self.migrated(), function, call) {
                Gorm::None => {}
                Gorm::Open => {
                    own.entries.insert((OPEN_TABLE, place()));
                }
                Gorm::Used(used) => {
                    for used in used {
                        let known = self.schema().table(&used.table);
                        let sure = used.proven || known.is_some();
                        let table = known.unwrap_or(&used.table).to_owned();
                        let key = (table, used.access, place());
                        *own.tables.entry(key).or_default() |= sure;
                    }
                }
            }
        }
        let shown = self.templates.shown(self.values, function, call);
        for (page, sure) in shown.files {
            *own.pages.entry(page).or_default() |= sure;
        }
        if shown.open {
            own.entries.insert((OPEN_TEMPLATE, place()));
        }
    }

    /// The tables of a text.
    fn sql(&self, function: usize, at: At, line: u32, own: &mut Own) {
        let text = self.values.text(function, at);
        if !sql::is_sql(&text) {
            return;
        }
        let schema = self.schema();
        let tables = sql::tables(&schema.with_ends(&text));
        let place = Place::line(self.values.index.path_of(function), line);
        for named in &tables.named {
            let table = match schema.table(&named.table) {
                Some(table) => Some((table.to_owned(), true)),
                None if schema.is_empty() && tables.complete => Some((named.table.clone(), false)),
                None => None,
            };
            if let Some((table, sure)) = table {
                let key = (table, named.access, place.clone());
                *own.tables.entry(key).or_default() |= sure;
            }
        }
        if tables.open && tables.complete {
            own.entries.insert((OPEN_TABLE, place));
        }
    }

    /// The tables that the repository makes: the `.sql` files in the order
    /// of their paths, then the texts of the code.
    fn schema(&self) -> &Schema {
        self.schema.get_or_init(|| {
            let mut schema = Schema::default();
            let files = self.files.all.iter();
            for path in files.filter(|path| sql::is_schema_file(path)) {
                if let Some(text) = (self.files.read)(path).filter(|text| sql::makes_tables(text)) {
                    schema.read(sql::without_down(&text));
                }
            }
            for source in &self.values.index.functions {
                // A function that undoes a migration drops its tables.
                if source.item.name.to_ascii_lowercase().starts_with("down") {
                    continue;
                }
                for step in &source.item.steps {
                    if let Step::Text(text, _) = step
                        && sql::makes_tables(text)
                    {
                        schema.read(sql::without_down(text));
                    }
                }
            }
            // The models of GORM are tables with no SQL text.
            for table in gorm::tables(self.values, self.migrated()) {
                schema.insert(&table);
            }
            schema
        })
    }
}
