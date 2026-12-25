//! The calls of CakePHP that read and write a table (35a).

use super::lookup::{alias, last};
use super::{Call, Data, Here, Of, Own, Tables};
use crate::parse::{Ask, Named, PhpFile};

/// The methods of a table that read it, and that write it.
const READS: [&str; 6] = ["all", "exists", "find", "findorcreate", "get", "loadinto"];
const WRITES: [&str; 11] = [
    "delete",
    "deleteall",
    "deletemany",
    "deletemanyorfail",
    "deleteorfail",
    "findorcreate",
    "save",
    "savemany",
    "savemanyorfail",
    "saveorfail",
    "updateall",
];
/// The methods of a query that name other tables.
pub(super) const JOINS: [&str; 5] = [
    "contain",
    "innerjoinwith",
    "leftjoinwith",
    "matching",
    "notmatching",
];
/// The methods of a query that give its rows.
const ENDS: [&str; 6] = ["all", "count", "execute", "first", "firstorfail", "toarray"];
/// The methods that CakePHP runs around a write.
const AROUND_SAVE: [&str; 3] = ["beforesave", "aftersave", "aftersavecommit"];
const AROUND_DELETE: [&str; 3] = ["beforedelete", "afterdelete", "afterdeletecommit"];

impl Tables<'_> {
    pub(super) fn cake_call(&self, of: Of, call: Call<'_>, here: &mut Here<'_>) -> Option<Of> {
        let word = call.words.first();
        let file = here.this.line[0].1;
        match call.method {
            "gettablelocator" | "tablelocator" => return Some(Of::Locator),
            // `FactoryLocator::get('Table')`.
            "get" if of == Of::Object("Cake\\Datasource\\FactoryLocator".to_owned()) => {
                return (word?.as_str() == "Table").then_some(Of::Locator);
            }
            "get" if of == Of::Locator => return self.asked(word?, file, call, here),
            _ => {}
        }
        match of {
            Of::Object(class) if class == "Cake\\ORM\\Table" => {
                self.unnamed(call, here);
                None
            }
            Of::Object(class) => {
                let is_this = class == here.this.name;
                let found = self.class(&class);
                let own = if is_this {
                    Some(here.this)
                } else {
                    found.as_deref()
                };
                if let Some(own) = own.filter(|own| own.method(call.method).is_some()) {
                    return self.run(own, call, here);
                }
                match (call.method, word) {
                    ("fetchtable" | "loadmodel", Some(word)) => self.asked(word, file, call, here),
                    ("fetchtable" | "loadmodel", None) => {
                        let data = self.default(here.this);
                        // The class below names the table of a base class.
                        if data.is_none() && !self.below.contains_key(here.this.path()) {
                            here.open(call.line);
                        }
                        data.map(|(_, data)| Of::Table(data))
                    }
                    ("paginate", word) if is_this => {
                        let data = match (call.given, word) {
                            (Some(Of::Query(data) | Of::Table(data)), _) => data.clone(),
                            (None, None) => self.default(here.this)?.1,
                            (None, Some(word)) if !word.is_empty() => self.table(word, file),
                            _ => return None,
                        };
                        here.read(&data, call.line);
                        None
                    }
                    _ => None,
                }
            }
            Of::Table(data) => self.of_table(data, call, here),
            Of::Query(data) => {
                if JOINS.contains(&call.method) {
                    self.joined(&data, call, "", here);
                }
                if matches!(call.method, "update" | "insert" | "delete") {
                    here.write(&data, call.line);
                }
                self.finder(&data, call, here);
                (!ENDS.contains(&call.method)).then_some(Of::Query(data))
            }
            Of::Open => {
                if JOINS.contains(&call.method) {
                    self.joined_here(call, here);
                }
                self.unnamed(call, here);
                Some(Of::Open)
            }
            _ => None,
        }
    }

    /// The table that a call names, by its name or by its class.
    fn asked(&self, word: &str, file: &PhpFile, call: Call<'_>, here: &mut Here<'_>) -> Option<Of> {
        if word.is_empty() {
            here.open(call.line);
            return None;
        }
        let own = self.class(word).and_then(|own| self.data(&own));
        Some(Of::Table(own.unwrap_or_else(|| self.table(word, file))))
    }

    /// A call that asks a table with no name.
    fn unnamed(&self, call: Call<'_>, here: &mut Here<'_>) {
        let asks = READS.contains(&call.method) || WRITES.contains(&call.method);
        if asks && call.method != "all" {
            here.open(call.line);
        }
    }

    fn of_table(&self, data: Data, call: Call<'_>, here: &mut Here<'_>) -> Option<Of> {
        let method = call.method;
        let own = data.class.as_deref().and_then(|class| self.class(class));
        let own = own.as_deref();
        if let Some(own) = own.filter(|own| own.method(method).is_some()) {
            let result = self.run(own, call, here);
            if method.starts_with("find") {
                here.read(&data, call.line);
                return result.or(Some(Of::Query(data)));
            }
            return result;
        }
        let by = method.starts_with("findby") || method.starts_with("findallby");
        if READS.contains(&method) || by || method == "paginate" {
            here.read(&data, call.line);
        }
        if WRITES.contains(&method) {
            here.write(&data, call.line);
            // `updateAll` and `deleteAll` run no method of the table.
            let around: &[&str] = match method {
                "deleteall" | "updateall" => &[],
                method if method.starts_with("delete") => &AROUND_DELETE,
                _ => &AROUND_SAVE,
            };
            let member = here.member;
            for name in around.iter().filter(|name| **name != member) {
                if let Some(own) = own {
                    here.step(own, name);
                }
            }
        }
        self.finder(&data, call, here);
        if method == "find" {
            self.joined(&data, call, "contain.", here);
        }
        // They write the table between the two, which has a name by rule.
        if matches!(method, "link" | "unlink" | "replacelinks") {
            here.open(call.line);
        }
        if method == "get" {
            self.joined(&data, call, "contain.", here);
        }
        if method.starts_with("save") || method.contains("entit") {
            for name in with(call, "associated.") {
                if let Some(other) = own.and_then(|own| self.association(own, last(name))) {
                    here.write(&other, call.line);
                }
            }
        }
        match method {
            "find" | "query" | "selectquery" => Some(Of::Query(data)),
            "updatequery" | "insertquery" | "deletequery" => {
                here.write(&data, call.line);
                Some(Of::Query(data))
            }
            // The name of the table stands for the table in a join.
            "gettable" => Some(Of::Table(data)),
            "getassociation" => {
                let other = self.association(own?, last(call.words.first()?))?;
                Some(Of::Table(other))
            }
            _ if by => Some(Of::Query(data)),
            _ => None,
        }
    }

    /// `find('open')` runs `findOpen`.
    fn finder(&self, data: &Data, call: Call<'_>, here: &mut Here<'_>) {
        let own = data.class.as_deref().and_then(|class| self.class(class));
        if call.method == "find"
            && let (Some(own), Some(word)) = (own, call.words.first())
        {
            here.step(&own, &format!("find{}", word.to_ascii_lowercase()));
        }
    }

    /// The table of an association that a table declares.
    pub(super) fn association(&self, own: &Own<'_>, name: &str) -> Option<Data> {
        let declared = own.line.iter().find_map(|(_, file)| {
            let word = file.conventions.iter().find(|word| {
                let declares = ["belongsTo", "hasOne", "hasMany"]
                    .iter()
                    .any(|call| word.written.starts_with(call));
                word.named == Named::Table && declares && alias(&word.written) == name
            });
            Some(self.table(&word?.word, file))
        });
        // `addAssociations(['belongsTo' => ['Members']])`.
        declared.or_else(|| {
            let asks = own.line.iter().flat_map(|(_, file)| &file.inside.members);
            let mut words = asks
                .flat_map(|member| &member.asks)
                .filter_map(|ask| match ask {
                    Ask::Call(_, method, words, ..) => Some((method.as_str(), words)),
                    _ => None,
                });
            let ends = format!(".{name}");
            words
                .any(|(method, words)| match method {
                    "addassociations" => words.iter().any(|word| word.ends_with(&ends)),
                    // PHP does not see the case of a method: `belongsto('Users')`.
                    "belongsto" | "hasone" | "hasmany" | "belongstomany" => {
                        words.first().is_some_and(|word| word == name)
                            && !words.iter().any(|word| word.starts_with("className."))
                    }
                    _ => false,
                })
                .then(|| self.table(name, own.line[0].1))
        })
    }

    /// The table with the name of the controller, or the one that it names.
    pub(super) fn default(&self, own: &Own<'_>) -> Option<(String, Data)> {
        let written = own
            .line
            .iter()
            .find_map(|(_, file)| file.inside.table.clone());
        let is_base = self.below.contains_key(own.path());
        let name = written.or_else(|| {
            if is_base {
                return None;
            }
            let name = super::names::short(&own.name).strip_suffix("Controller")?;
            Some(name.to_owned())
        })?;
        let data = self.table(&name, own.line[0].1);
        Some((name, data))
    }
}

fn with<'a>(call: Call<'a>, start: &'a str) -> impl Iterator<Item = &'a str> {
    let words = call.words.iter();
    words.filter_map(move |word| word.strip_prefix(start))
}
