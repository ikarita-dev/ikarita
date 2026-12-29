//! The steps of one function, one after the other: each one has a value,
//! and it can reach a function, a table or a template.

use ikarita_model::{Place, is_query_file};

use super::{Follower, Reached, Value};
use crate::request::follow::names::{Def, Space};
use crate::request::outline::{At, MethodCall, Names, Step, Text, TypeKind, TypeText};
use crate::request::words::{is_query_method, is_same_method};
use ikarita_model::sql::{sure_tables, tables};

/// One function as it is followed.
pub(super) struct Run<'f, 'a> {
    pub follower: &'f Follower<'a>,
    pub module: usize,
    pub file: &'a str,
    /// The first line of the function.
    pub line: u32,
    pub steps: &'a [Step],
    pub parameters: &'a [Option<At>],
    pub values: Vec<Value>,
    pub reached: Reached,
}

impl Run<'_, '_> {
    fn at(&self, at: At) -> Value {
        self.values.get(at as usize).cloned().unwrap_or_default()
    }

    pub(super) fn step(&mut self, step: &Step) -> Value {
        match step {
            Step::Typed(ty) => self.follower.typed(ty, self.module),
            Step::Path(names) => self.path(names, self.module),
            Step::Call(to, args, line) => {
                self.query_call(*to, args, *line);
                match self.at(*to) {
                    Value::Function(own) => self.result(own),
                    made @ Value::Type(_) => made,
                    _ => Value::Unknown,
                }
            }
            Step::Method(call) => self.method(call),
            Step::Field(on, name) => self.field(&self.at(*on), name),
            Step::Make(names) => self.made(names),
            Step::Tuple(places) => {
                let places = places.iter();
                Value::Tuple(
                    places
                        .map(|at| at.map_or(Value::Unknown, |at| self.at(at)))
                        .collect(),
                )
            }
            Step::Either(values) => {
                let mut values = values.iter().map(|at| self.at(*at));
                values
                    .find(|value| *value != Value::Unknown)
                    .unwrap_or_default()
            }
            Step::Text(text, line) => {
                self.sql(text, self.module, Place::line(self.file, *line));
                Value::Unknown
            }
            Step::File(path, from_crate, line) => {
                let krate = self.follower.index.modules[self.module].krate;
                let folder = if *from_crate {
                    self.follower.folders.get(krate).copied().unwrap_or("")
                } else {
                    ikarita_model::repo_path::folder_of(self.file)
                };
                let full = ikarita_model::page_files::joined(folder, path);
                if let Some(full) = full
                    && let Some(text) = (self.follower.read)(&full)
                {
                    self.tables(&text, &Place::line(self.file, *line));
                    if is_query_file(&full) {
                        self.reached.queries.insert(full);
                    }
                }
                Value::Unknown
            }
            Step::Macro(names) => {
                self.macro_call(names);
                Value::Unknown
            }
            Step::Closure(_) | Step::OtherRoute(_) => Value::Unknown,
        }
    }

    /// The value of a function when the code calls it.
    fn result(&self, function: usize) -> Value {
        let source = &self.follower.index.functions[function];
        self.follower.typed(&source.item.result, source.module)
    }

    fn reach(&mut self, functions: &[usize], sure: bool) {
        for function in functions {
            let own = self.reached.functions.entry(*function).or_default();
            *own |= sure;
        }
    }

    fn path(&mut self, names: &Names, module: usize) -> Value {
        self.built_query(names);
        match self.follower.index.resolve(module, names, Space::Value) {
            Some(Def::Function(own)) => {
                self.reach(&[own], true);
                Value::Function(own)
            }
            Some(Def::Constant(own)) => {
                self.constant(own);
                Value::Unknown
            }
            // The name of a tuple struct makes a value of it.
            Some(Def::Type(own)) => self.of_type(own),
            Some(Def::Member(ty, name)) => self.member(ty, &name, names, module),
            Some(Def::Module(_)) => Value::Unknown,
            None => {
                let all = self.follower.constants(names, module);
                self.constants(&all);
                Value::Unknown
            }
        }
    }

    fn member(&mut self, ty: usize, name: &str, names: &Names, module: usize) -> Value {
        let index = self.follower.index;
        // `Store::open` of `type Store = Pool<Db>;`.
        let ty = match &index.types[ty].item.kind {
            TypeKind::Alias(alias) => match self.follower.typed(alias, index.types[ty].module) {
                Value::Type(own) => own,
                _ => return Value::Unknown,
            },
            _ => ty,
        };
        let (own, sure) = self.follower.methods(ty, name);
        if let Some(first) = own.first() {
            self.reach(&own, sure);
            return Value::Function(*first);
        }
        let constants = self.follower.constants(names, module);
        if !constants.is_empty() {
            self.constants(&constants);
            return Value::Unknown;
        }
        // A variant of an enum, or a function that a macro writes.
        if name.starts_with(char::is_uppercase) {
            self.of_type(ty)
        } else {
            Value::Unknown
        }
    }

    /// A new value of a type: the function shows its template.
    fn of_type(&mut self, ty: usize) -> Value {
        if self.follower.index.types[ty].item.template.is_some() {
            self.reached.templates.insert(ty);
        }
        Value::Type(ty)
    }

    fn made(&mut self, names: &Names) -> Value {
        let index = self.follower.index;
        let found = index.resolve(self.module, names, Space::Type);
        let found = found.or_else(|| index.resolve(self.module, names, Space::Value));
        match found {
            Some(Def::Type(own) | Def::Member(own, _)) => {
                let alias = matches!(index.types[own].item.kind, TypeKind::Alias(_));
                if !alias {
                    return self.of_type(own);
                }
                match self
                    .follower
                    .typed(&TypeText::Path(names.clone(), Vec::new()), self.module)
                {
                    Value::Type(own) => self.of_type(own),
                    other => other,
                }
            }
            _ => Value::Unknown,
        }
    }

    fn method(&mut self, call: &MethodCall) -> Value {
        let on = call.on.map(|on| self.at(on)).unwrap_or_default();
        if let Value::Type(ty) = &on {
            let (own, sure) = self.follower.methods(*ty, &call.name);
            if let Some(first) = own.first() {
                if let Some(number) = self.follower.text_parameter(*first) {
                    let line = if call.line > 0 { call.line } else { self.line };
                    self.query(call.args.get(number).copied().flatten(), line);
                }
                self.reach(&own, sure);
                return self.result(*first);
            }
        }
        if is_query_method(&call.name, call.args.len()) {
            self.library_query(call.args.first().copied().flatten(), call.line);
        }
        if is_same_method(&call.name) {
            on
        } else {
            Value::Unknown
        }
    }

    fn field(&self, on: &Value, name: &str) -> Value {
        match on {
            Value::Tuple(places) => {
                let place = name.parse::<usize>().ok();
                place
                    .and_then(|place| places.get(place).cloned())
                    .unwrap_or_default()
            }
            Value::Type(ty) => {
                let source = &self.follower.index.types[*ty];
                let TypeKind::Fields(fields) = &source.item.kind else {
                    return Value::Unknown;
                };
                // The pattern of a struct can have a path too: `shop::App { store }`.
                let plain = name.rsplit_once('.').map_or(name, |(_, own)| own);
                let named = |name: &str| fields.iter().find(|(own, _)| own == name);
                let field = named(name).or_else(|| named(plain));
                match field {
                    Some((_, ty)) => self.follower.typed(ty, source.module),
                    // `state.0` of `state: State<App>`: the value inside.
                    None if name == "0" => on.clone(),
                    None => Value::Unknown,
                }
            }
            _ => Value::Unknown,
        }
    }

    pub(super) fn constant(&mut self, constant: usize) {
        let source = &self.follower.index.constants[constant];
        let place = Place::line(source.file, source.item.line);
        self.sql(&source.item.text, source.module, place);
    }

    fn macro_call(&mut self, names: &Names) {
        let index = self.follower.index;
        let Some(last) = names.last() else {
            return;
        };
        let own = index.modules[self.module].krate;
        let found = index.macros.get(&(own, last.as_str())).or_else(|| {
            let library = index.resolve(self.module, names.get(..1)?, Space::Holder)?;
            let Def::Module(library) = library else {
                return None;
            };
            index
                .macros
                .get(&(index.modules[library].krate, last.as_str()))
        });
        let Some(found) = found else {
            return;
        };
        for (text, line) in &found.item.texts {
            self.sql(text, found.module, Place::line(found.file, *line));
        }
        for names in &found.item.calls {
            self.path(names, found.module);
        }
    }

    fn sql(&mut self, text: &Text, module: usize, place: Place) {
        let text = self.follower.fixed(text, module);
        if ikarita_model::sql::is_sql(&text) {
            self.tables(&text, &place);
        }
    }

    fn tables(&mut self, text: &str, place: &Place) {
        let found = tables(text);
        if found.named.is_empty() && !found.open {
            return;
        }
        let schema = (self.follower.schema)();
        if !schema.is_empty() {
            let missing = sure_tables(text).into_iter();
            let missing = missing.filter(|table| schema.table(table).is_none());
            let missing = missing.map(|table| (table, place.clone()));
            self.reached.missing.extend(missing);
        }
        for named in found.named {
            let known = schema.table(&named.table);
            let sure = known.is_some();
            if !sure && !(schema.is_empty() && found.complete) {
                continue;
            }
            let table = known.map_or(named.table, str::to_owned);
            let own = (Some((table, named.access)), place.clone());
            self.reached.tables.insert(own, sure);
        }
        if found.open {
            self.reached.tables.insert((None, place.clone()), true);
        }
    }
}
