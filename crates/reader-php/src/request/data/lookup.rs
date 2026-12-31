//! The classes, their tables and their properties (35a).

use std::rc::Rc;

use super::super::layouts::bases;
use super::super::stations::is_model;
use super::laravel::AUTH;
use super::names::{of_model, short, underscore};
use super::{Data, Here, Of, Own, Tables};
use crate::cake;
use crate::parse::{Ask, Named, PhpFile};

/// The attribute of a model with the name of its table.
const TABLE: &str = "Illuminate\\Database\\Eloquent\\Attributes\\Table";

impl<'c> Tables<'c> {
    pub(super) fn of_file(&self, path: &str, file: &'c PhpFile) -> Own<'c> {
        let context = self.context;
        let mut line = vec![(path.to_owned(), file)];
        for base in bases(context.files, context.classes, self.at, path) {
            if let Some(file) = context.files.code(&base) {
                line.push((base, file));
            }
        }
        let name = file.decls.first().map(|decl| decl.name.clone());
        Own {
            name: name.unwrap_or_else(|| path.to_owned()),
            line,
            model: is_model(context.files, context.classes, self.at, path),
        }
    }

    pub(super) fn class(&self, name: &str) -> Option<Rc<Own<'c>>> {
        if let Some(known) = self.known.borrow().get(name) {
            return known.clone();
        }
        let path = self.context.classes.file(self.at, name);
        let own = path.and_then(|path| {
            let file = self.context.files.code(&path)?;
            Some(Rc::new(self.of_file(&path, file)))
        });
        self.known.borrow_mut().insert(name.to_owned(), own.clone());
        own
    }

    pub(super) fn has_table(&self, own: &Own<'_>) -> bool {
        // The row of CakePHP is no table; an abstract class has no rows,
        // but it can name the table of the classes below it.
        let file = own.line[0].1;
        let is_abstract = file.decls.first().is_some_and(|decl| decl.is_abstract);
        own.model
            && !self.parents.contains(own.path())
            && (!is_abstract || fixed_table(file).is_some())
            && (!self.cake || short(&own.name).ends_with("Table"))
    }

    /// The table of a class.
    pub(super) fn data(&self, own: &Own<'_>) -> Option<Data> {
        self.has_table(own).then(|| Data {
            class: Some(own.name.clone()),
            table: self.name(own),
        })
    }

    fn name(&self, own: &Own<'_>) -> String {
        if let Some(name) = self.names.borrow().get(&own.name) {
            return name.clone();
        }
        let name = self.written(own).unwrap_or_else(|| {
            if self.cake {
                underscore(short(&own.name).trim_end_matches("Table"))
            } else {
                of_model(&own.name)
            }
        });
        let mut names = self.names.borrow_mut();
        names.insert(own.name.clone(), name.clone());
        name
    }

    /// The name of the table that the class or a class above it writes.
    pub(super) fn written(&self, own: &Own<'_>) -> Option<String> {
        own.line.iter().find_map(|(_, file)| {
            let of = |ask: &Ask| match ask {
                Ask::Call(_, method, words, ..) if method == "settable" => {
                    words.first().filter(|word| !word.is_empty()).cloned()
                }
                _ => None,
            };
            // Only at the start: another method can change it for one query.
            let mut members = file.inside.members.iter();
            let start = members.find(|member| member.name == "initialize");
            let mut asks = start.into_iter().flat_map(|member| &member.asks);
            fixed_table(file).or_else(|| asks.find_map(of))
        })
    }

    /// The one model that extends or has the type of a user.
    pub(super) fn signs_in(&self) -> Option<String> {
        if self.cake {
            return None;
        }
        let files = self.context.kept[self.at].iter();
        let mut users = files.filter_map(|path| {
            let file = self.context.files.code(path)?;
            let decl = file.decls.first()?;
            let is = |name: &String| AUTH.contains(&name.as_str());
            (decl.extends.iter().any(is) || file.inside.implements.iter().any(is))
                .then(|| decl.name.clone())
        });
        let user = users.next()?;
        users.next().is_none().then_some(user)
    }

    /// A table of CakePHP by its name, also with a plugin: `Shop.Orders`.
    /// A table can have no class.
    pub(super) fn table(&self, word: &str, file: &PhpFile) -> Data {
        let convention = crate::parse::Convention {
            named: Named::Table,
            word: word.to_owned(),
            written: String::new(),
            line: 0,
        };
        let class = cake::class_of(&self.context.run.apps, self.at, file, &convention);
        let own = class.and_then(|class| self.class(&class));
        own.and_then(|own| self.data(&own)).unwrap_or_else(|| Data {
            class: None,
            table: underscore(last(word)),
        })
    }

    /// The object of a property.
    pub(super) fn property(
        &self,
        of: &Of,
        name: &str,
        line: u32,
        here: &mut Here<'_>,
    ) -> Option<Of> {
        let class = match of {
            Of::Object(class) => class,
            Of::Table(data) | Of::Row(data) | Of::Model(data) => data.class.as_ref()?,
            _ => return None,
        };
        let own = self.class(class);
        let own = own.as_deref().filter(|own| own.name != here.this.name);
        let own = own.unwrap_or(here.this);
        if own.name != *class {
            return None;
        }
        if let (Of::Row(_), false) = (of, self.cake) {
            // A relation of a model is a property too, and it reads.
            let relation = self.relation(own, &name.to_ascii_lowercase(), here.depth);
            match relation {
                Some(Of::Between(data, between)) => {
                    here.read(&data, line);
                    here.reads(&between, line);
                    return Some(Of::Row(data));
                }
                Some(Of::Query(data)) => {
                    here.read(&data, line);
                    return Some(Of::Row(data));
                }
                _ => {}
            }
        }
        let held = self.held(own, name, here.depth);
        // An association of a table, also one that a plugin adds to it.
        held.or_else(|| {
            let Of::Table(_) = of else { return None };
            let is_word = name.starts_with(|letter: char| letter.is_ascii_uppercase());
            let data = self.association(own, name);
            let data = data.or_else(|| {
                let data = is_word.then(|| self.table(name, own.line[0].1))?;
                data.class.is_some().then_some(data)
            });
            data.map(Of::Table)
        })
    }

    fn held(&self, own: &Own<'_>, name: &str, depth: usize) -> Option<Of> {
        let key = (own.name.clone(), format!("${name}"));
        self.given.first(key, || self.found(own, name, depth))
    }

    fn found(&self, own: &Own<'_>, name: &str, depth: usize) -> Option<Of> {
        let lower = name.to_ascii_lowercase();
        let typed = own.line.iter().find_map(|(_, file)| {
            let mut holds = file.inside.holds.iter();
            holds.find(|(own, _)| *own == lower)
        });
        let typed = typed.map(|(_, class)| class.as_str());
        if let Some(class) = typed.filter(|class| *class != "Cake\\ORM\\Table") {
            return self.object(class);
        }
        if self.cake && !own.model {
            let default = self.default(own).filter(|(word, _)| last(word) == name);
            if let Some((_, data)) = default {
                return Some(Of::Table(data));
            }
        }
        for (path, file) in &own.line {
            for word in &file.conventions {
                let is_named = match word.named {
                    Named::Table => alias(&word.written) == name || last(&word.word) == name,
                    Named::Component | Named::Property => last(&word.word) == name,
                    Named::Behavior => false,
                };
                if !is_named || !self.cake {
                    continue;
                }
                if word.named == Named::Table {
                    return Some(Of::Table(self.table(&word.word, file)));
                }
                let class = cake::class_of(&self.context.run.apps, self.at, file, word);
                if let Some(class) = class {
                    return if word.named == Named::Property {
                        Some(Of::Table(self.table(&word.word, file)))
                    } else {
                        self.object(&class)
                    };
                }
            }
            let sets = file.inside.members.iter().filter(|member| {
                let mut sets = member.sets.iter();
                sets.any(|(own, _)| own == name)
            });
            for member in sets {
                if depth >= super::DEPTH {
                    self.given.stop();
                    break;
                }
                let mut here = Here {
                    path,
                    member: &member.name,
                    this: own,
                    out: None,
                    depth: depth + 1,
                    sure: true,
                };
                let values = self.follow(member, &mut here);
                let mut sets = member.sets.iter().filter(|(own, _)| own == name);
                let value = sets.find_map(|(_, at)| values.get(*at as usize).cloned().flatten());
                if value.is_some() {
                    return value;
                }
            }
        }
        typed.map(|_| Of::Open)
    }
}

/// `Orders` of `Shop.Orders`.
pub(super) fn last(word: &str) -> &str {
    word.rsplit(['.', '/']).next().unwrap_or(word)
}

/// The name that the code gives to a table: `Buyers` of `belongsTo Buyers`.
pub(super) fn alias(written: &str) -> &str {
    last(written.split_once(' ').map_or(written, |(_, name)| name))
}

/// The name that a class gives to its table: a property, or the attribute
/// `#[Table('orders')]` of Laravel.
fn fixed_table(file: &PhpFile) -> Option<String> {
    let mut all = file.decls.iter().flat_map(|decl| &decl.attributes);
    let table = || {
        let own = all.find(|own| own.name == TABLE)?;
        let mut args = own.args.iter().enumerate();
        let name = args.find(|(at, arg)| match &arg.name {
            Some(name) => name == "name",
            None => *at == 0,
        });
        name.and_then(|(_, arg)| arg.value.text())
            .map(str::to_owned)
    };
    file.inside.table.clone().or_else(table)
}
