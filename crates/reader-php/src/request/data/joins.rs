//! The tables that a query reads together with its own one: the joins, the associations of CakePHP and the relations of Laravel, with the table between two (35a).

use super::lookup::last;
use super::names::underscore;
use super::{Call, Data, Here, Of, Own, Tables};
use crate::parse::{Ask, Join};

/// The options of `contain`: they are no association.
const OPTIONS: [&str; 15] = [
    "associations",
    "conditions",
    "fields",
    "finder",
    "foreignKey",
    "includeFields",
    "joinType",
    "matching",
    "negateMatch",
    "queryBuilder",
    "sort",
    "strategy",
    "propertyName",
    "cascadeCallbacks",
    "className",
];

impl Tables<'_> {
    /// A table that a query joins: its fixed text, or a value.
    pub(super) fn join(
        &self,
        of: Option<&Of>,
        join: &Join,
        value: Option<Of>,
        here: &mut Here<'_>,
    ) {
        let is_query = matches!(
            of,
            Some(Of::Query(_) | Of::Between(..) | Of::Named(_) | Of::Model(_) | Of::Open)
        );
        if !is_query && !(join.sure && of.is_none()) {
            return;
        }
        let line = join.line;
        if !join.table.is_empty() {
            return here.reads(&join.table, line);
        }
        match value {
            // `find` of the query itself already reads its table.
            Some(Of::Query(_) | Of::Named(_) | Of::Open) if self.cake => {}
            Some(Of::Query(data) | Of::Row(data) | Of::Model(data) | Of::Table(data)) => {
                here.read(&data, line);
            }
            Some(Of::Between(data, between)) => {
                here.read(&data, line);
                here.reads(&between, line);
            }
            Some(Of::Named(table)) => here.reads(&table, line),
            _ => here.open(line),
        }
    }

    /// The tables that a query names by its associations: `Loans.Members`.
    pub(super) fn joined(&self, data: &Data, call: Call<'_>, start: &str, here: &mut Here<'_>) {
        let words = call.words.iter();
        for path in words.filter_map(|word| word.strip_prefix(start)) {
            let mut of = Some(data.clone());
            for name in path.split('.') {
                if OPTIONS.contains(&name) {
                    break;
                }
                let own = of.and_then(|of| self.class(of.class.as_deref()?));
                let Some(own) = own else {
                    here.open(call.line);
                    break;
                };
                of = self.association(&own, name);
                let Some(other) = &of else {
                    here.open(call.line);
                    break;
                };
                here.read(other, call.line);
                if let Some(between) = self.table_between(&own, name, other) {
                    here.reads(&between, call.line);
                }
            }
        }
    }

    /// `contain` of a query that the code of a table gets: it is probably a
    /// query of this table.
    pub(super) fn joined_here(&self, call: Call<'_>, here: &mut Here<'_>) {
        let own = self.data(here.this);
        let names = |own: &Data| {
            let own = own.class.as_deref().and_then(|class| self.class(class));
            let mut words = call.words.iter();
            own.is_some_and(|own| {
                words.all(|path| {
                    let name = path.split('.').next().unwrap_or_default();
                    self.association(&own, name).is_some()
                })
            })
        };
        match own.filter(names) {
            Some(data) => {
                let sure = std::mem::replace(&mut here.sure, false);
                self.joined(&data, call, "", here);
                here.sure = sure;
            }
            // The class that uses a trait says it.
            None if self.mixins.contains(here.this.path()) => {}
            None => here.open(call.line),
        }
    }

    /// The query of a relation: `lines.product` of a query.
    pub(super) fn by_name(&self, of: &Of, name: &str, here: &Here<'_>) -> Option<Of> {
        let (Of::Query(data) | Of::Between(data, _) | Of::Model(data) | Of::Row(data)) = of else {
            return None;
        };
        let mut data = data.clone();
        for name in name.split([':', ' ']).next()?.split('.') {
            let own = self.class(data.class.as_deref()?)?;
            data = if self.cake {
                self.association(&own, name)?
            } else {
                match self.relation(&own, &name.to_ascii_lowercase(), here.depth)? {
                    Of::Query(data) | Of::Between(data, _) => data,
                    _ => return None,
                }
            };
        }
        Some(Of::Query(data))
    }

    /// The table between two tables of CakePHP: `belongsToMany('Tags')`.
    fn table_between(&self, own: &Own<'_>, name: &str, other: &Data) -> Option<String> {
        let mut files = own.line.iter();
        let (file, words, start) = files.find_map(|(_, file)| {
            let mut asks = file.inside.members.iter().flat_map(|member| &member.asks);
            asks.find_map(|ask| match ask {
                Ask::Call(_, method, words, ..) if method == "belongstomany" => {
                    let is = words.first().is_some_and(|word| last(word) == name);
                    is.then(|| (*file, words, String::new()))
                }
                Ask::Call(_, method, words, ..) if method == "addassociations" => {
                    let start = format!("belongsToMany.{name}");
                    words
                        .contains(&start)
                        .then(|| (*file, words, format!("{start}.")))
                }
                _ => None,
            })
        })?;
        let option = |option: &str| {
            let start = format!("{start}{option}.");
            words.iter().find_map(|word| word.strip_prefix(&start))
        };
        if let Some(table) = option("joinTable") {
            return Some(table.to_owned());
        }
        if let Some(class) = option("through") {
            let named = self.class(class).and_then(|own| self.data(&own));
            return Some(named.unwrap_or_else(|| self.table(class, file)).table);
        }
        let mut names = [underscore(&self.data(own)?.table), other.table.clone()];
        names.sort_unstable();
        Some(names.join("_"))
    }

    /// The tables of the relations that a call names: `lines.product`.
    pub(super) fn related(&self, own: &Own<'_>, call: Call<'_>, here: &mut Here<'_>) {
        for path in call.words {
            let mut of: Option<Data> = None;
            for name in path.split([':', ' ']).next().unwrap_or_default().split('.') {
                let next = of.and_then(|of| self.class(of.class.as_deref()?));
                let at = next.as_deref().unwrap_or(own);
                match self.relation(at, &name.to_ascii_lowercase(), here.depth) {
                    Some(Of::Query(data)) => {
                        here.read(&data, call.line);
                        of = Some(data);
                    }
                    Some(Of::Between(data, between)) => {
                        here.read(&data, call.line);
                        here.reads(&between, call.line);
                        of = Some(data);
                    }
                    _ => {
                        here.open(call.line);
                        break;
                    }
                }
            }
        }
    }
}
