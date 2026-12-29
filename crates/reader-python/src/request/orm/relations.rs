//! The relations of a table (33l): what SQLAlchemy reads and writes by itself,
//! because `relationship(…)` says it.

use super::super::code::{Code, Id};
use super::super::outline::{Bind, Call, Ex};
use super::{Tables, around, columns};

/// `tasks = relationship("Task", lazy="selectin")`.
#[derive(Clone, Debug)]
pub(in crate::request) struct Relation {
    pub name: String,
    /// The class that writes it, and the line.
    pub class: Id,
    pub line: u32,
    pub to: usize,
    /// The table between the two: `secondary`, `link_model`.
    pub between: Option<usize>,
    /// Each row brings its own rows of the other table with it.
    pub is_eager: bool,
    /// To remove a row looks for the rows that point to it.
    pub on_delete: bool,
    /// To remove a row removes them too.
    pub removes: bool,
}

/// The values of `lazy` that read the other table at once.
const EAGER: [&str; 4] = ["immediate", "joined", "selectin", "subquery"];

fn text(ex: Option<&Ex>) -> &str {
    match ex {
        Some(Ex::Text(text, _)) => text,
        _ => "",
    }
}

/// The names in a type: `Mapped[list["Task"]]`.
fn names<'e>(ex: &'e Ex, found: &mut Vec<&'e Ex>) {
    match ex {
        Ex::Name(_) | Ex::Field(..) | Ex::Text(..) => found.push(ex),
        ex => ex.inner().into_iter().for_each(|own| names(own, found)),
    }
}

impl<'r> Tables<'r> {
    /// The table of a class that a relation names. Two classes can have the
    /// same name: the file says which one, else nobody does.
    fn target(&self, code: &Code<'_>, ex: &Ex, scope: Id) -> Option<usize> {
        if let Some(own) = self.named_class(code, ex, scope) {
            return Some(own);
        }
        let Ex::Text(text, _) = ex else {
            return None;
        };
        let words = text.split(|c: char| !c.is_alphanumeric() && c != '_' && c != '.');
        words.filter(|own| !own.is_empty()).find_map(|word| {
            let mut names = word.split('.');
            let first = Ex::Name(names.next()?.to_owned());
            let own = names.fold(first, |on, name| Ex::Field(Box::new(on), name.to_owned()));
            self.named_class(code, &own, scope).or_else(|| {
                let last = own.last();
                let mut all = self.all.iter().enumerate().filter(|(_, own)| {
                    let class = own.class.map(|own| code.class(own).name.as_str());
                    class.is_some_and(|name| name.rsplit('.').next() == Some(last))
                });
                let (at, _) = all.next()?;
                all.next().is_none().then_some(at)
            })
        })
    }

    fn named_class(&self, code: &Code<'_>, ex: &Ex, scope: Id) -> Option<usize> {
        match code.type_of(ex, scope, 0)? {
            super::super::code::Type::Class(id) => self.of_class(id),
            super::super::code::Type::Lib(_) => None,
        }
    }

    /// The relations and the keys of each table.
    pub(super) fn join(&mut self, code: &Code<'r>) {
        let keys: Vec<Vec<String>> = self
            .all
            .iter()
            .map(|own| columns::keys(code, own))
            .collect();
        for (own, keys) in self.all.iter_mut().zip(keys) {
            own.keys = keys;
        }
        for at in 0..self.all.len() {
            let fields = self.all[at].fields.clone();
            let found = fields.into_iter().filter_map(|(name, bind, class)| {
                let Bind::Value(Some(Ex::Call(call)), of) = bind else {
                    return None;
                };
                let scope = around(code, class);
                let is_own = columns::is_relation(code, call, scope);
                is_own.then(|| self.relation(code, at, (name, class), call, of.as_ref()))?
            });
            self.all[at].relations = found.collect();
        }
    }

    fn relation(
        &self,
        code: &Code<'r>,
        at: usize,
        (name, class): (&str, Id),
        call: &'r Call,
        of: Option<&'r Ex>,
    ) -> Option<Relation> {
        let scope = around(code, class);
        let mut said = Vec::new();
        for ex in call.args.first().into_iter().chain(of) {
            names(ex, &mut said);
        }
        let to = said.iter().find_map(|ex| self.target(code, ex, scope))?;
        let between = call.of("secondary").or_else(|| call.of("link_model"));
        let between = between.and_then(|ex| match ex {
            Ex::Text(text, _) => self.all.iter().position(|own| own.name == *text),
            ex => self.table(code, ex, scope),
        });
        let (own, other) = (&self.all[at], &self.all[to]);
        // The key is on the other side: its rows point to this one.
        let is_above =
            other.keys.contains(&own.name) && (to == at || !own.keys.contains(&other.name));
        let cascade = text(call.of("cascade"));
        let is_view = call.of("viewonly").is_some();
        let on_delete = !is_view && call.of("passive_deletes").is_none();
        Some(Relation {
            name: name.to_owned(),
            class,
            line: call.line,
            to,
            between,
            is_eager: EAGER.contains(&text(call.of("lazy"))),
            on_delete: on_delete && (is_above || between.is_some()),
            removes: cascade.contains("delete")
                || cascade.contains("all")
                || call.of("cascade_delete").is_some(),
        })
    }
}
