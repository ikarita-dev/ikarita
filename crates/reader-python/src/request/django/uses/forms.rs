//! What a form of Django and a serializer of its REST framework read and write
//! by themselves: the rows of a choice, a serializer inside another one, and
//! the row of `save()`.

use ikarita_model::TableAccess::{Read, Write};

use super::super::classes::Own;
use super::super::kinds::Kind;
use super::Reader;
use crate::request::code::{Id, Value};
use crate::request::outline::{Call, Ex};

/// The fields of a serializer that show another value than the key.
const OTHER: [&str; 2] = ["SlugRelatedField", "StringRelatedField"];

impl<'r> Reader<'_, 'r> {
    /// True for `Form({"shop": shop.pk})`: the code gives the data itself, so a
    /// request does not choose a value for each field.
    pub(super) fn has_own_data(&self, call: &'r Call) -> bool {
        let Some(data) = call.args.first().or_else(|| call.of("data")) else {
            return false;
        };
        let data = match self.kinds.code.value(data, self.scope, 0) {
            Some(Value::Bound(own)) if !own.each => own.value.unwrap_or(data),
            _ => data,
        };
        let mut front = vec![data];
        while let Some(ex) = front.pop() {
            if matches!(ex, Ex::Name(name) if name == "request") {
                return false;
            }
            front.extend(ex.inner());
        }
        matches!(data, Ex::List(_))
    }

    /// The start of an object of the app.
    pub(super) fn started(&mut self, own: Own, line: u32) {
        if let Some(to) = self.kinds.method(Kind::Object(own), "__init__") {
            self.step(to, line);
        }
    }

    /// The rows that a person can choose in a new form.
    pub(super) fn made(&mut self, form: Own, line: u32) {
        if self.kinds.is_serializer(form.class) || !self.kinds.is_form(form.class) {
            return;
        }
        self.asked(form.class, line);
        if let Some(model) = self.kinds.form_model(form.class) {
            let names = self.kinds.model_fields(form.class);
            self.choices(model, &names, line);
            if self.held == Some(true) {
                self.filled(form.class, model, line);
            }
        }
    }

    /// The rows of each field with a relation. A form lists no tags: the person
    /// writes them. A row that the table has shows the ones that it has.
    pub(super) fn choices(&mut self, model: usize, names: &[&'r str], line: u32) {
        let has_row = self.held == Some(true);
        for name in names {
            let Some(own) = self.kinds.models.relation(model, name, false) else {
                continue;
            };
            if has_row || !own.is_tags {
                self.add(own.to, Read, line);
            }
            if let Some(between) = own.between.filter(|_| has_row) {
                self.add(between, Read, line);
            }
        }
    }

    /// `queryset=Shop.objects.all()` of a field.
    fn asked(&mut self, class: Id, line: u32) {
        for (_, call, own) in self.kinds.declared(class) {
            let scope = super::super::classes::around(self.kinds.code, own);
            if let Some(ex) = call.of("queryset")
                && let Some(Kind::Set(model) | Kind::Model(model)) = self.kinds.of(ex, scope, None)
            {
                self.add(model, Read, line);
            }
        }
    }

    /// The check of new data: the methods of the form and of its model, and the
    /// rows that the keys name.
    pub(super) fn checked(&mut self, form: Own, line: u32) {
        for to in self.kinds.checks(form) {
            self.step(to, line);
        }
        let Some(model) = self.kinds.form_model(form.class) else {
            return;
        };
        if self.kinds.is_serializer(form.class) {
            self.asked(form.class, line);
            let names = self.kinds.model_fields(form.class);
            let before = self.held.take();
            self.choices(model, &names, line);
            self.held = before;
            return;
        }
        for name in ["clean", "full_clean", "clean_fields", "validate_unique"] {
            if let Some(to) = self.kinds.method(Kind::Row(model), name) {
                self.step(to, line);
            }
        }
    }

    /// A method of a form or of a serializer. `is_own` is true for one that the
    /// app writes itself.
    pub(super) fn form(&mut self, own: Own, name: &str, is_own: bool, line: u32) {
        if !self.kinds.is_form(own.class) {
            return;
        }
        let is_serializer = self.kinds.is_serializer(own.class);
        match name {
            "full_clean" | "is_valid" => self.checked(own, line),
            _ if is_own => {}
            "save" => {
                let scope = self.kinds.code.function(self.scope).name.as_str();
                let new = match scope.rsplit('.').next().unwrap_or_default() {
                    "create" | "perform_create" | "post" => Some("create"),
                    "partial_update" | "patch" | "perform_update" | "put" | "update" => {
                        Some("update")
                    }
                    _ => None,
                };
                self.stored(own, new, line);
            }
            "save_m2m" if !is_serializer => self.with_others(own, line),
            "create" | "update" if is_serializer => {
                self.stores(own, Some(name == "create"), line);
            }
            "to_representation" if is_serializer => self.shown(own, line, 0),
            _ => {}
        }
    }

    /// The save of a form or of a serializer; `new` is `create` or `update`,
    /// when the code says which one.
    pub(super) fn saves(&mut self, form: Own, new: Option<&str>, line: u32) {
        let object = Kind::Object(form);
        if let Some(to) = self.kinds.method(object, "save") {
            self.step(to, line);
            return;
        }
        self.stored(form, new, line);
    }

    /// What `save()` of Django does with the form.
    pub(super) fn stored(&mut self, form: Own, new: Option<&str>, line: u32) {
        if self.kinds.is_serializer(form.class) {
            let own = |name: &str| self.kinds.method(Kind::Object(form), name);
            match new {
                Some(name) => {
                    if let Some(to) = own(name) {
                        self.step(to, line);
                        return;
                    }
                }
                // `create` or `update`: the code does not say which one.
                None if own("create").is_some() || own("update").is_some() => {
                    if let Some(model) = self.kinds.form_model(form.class) {
                        self.save(model, None, line);
                    }
                    return;
                }
                None => {}
            }
        }
        self.stores(form, new.map(|name| name == "create"), line);
    }

    /// The row of the form, and the rows that it joins with others.
    fn stores(&mut self, form: Own, is_new: Option<bool>, line: u32) {
        let Some(model) = self.kinds.form_model(form.class) else {
            return;
        };
        self.save(model, is_new, line);
        self.with_others(form, line);
    }

    /// The save of a form gives a row the others that a person chose.
    pub(super) fn chosen_rows(&mut self, model: usize, names: &[&'r str], line: u32) {
        for name in names {
            let own = self.kinds.models.relation(model, name, false);
            if let Some(between) = own.and_then(|own| own.between) {
                self.add(between, Write, line);
                self.add(between, Read, line);
            }
        }
    }

    /// `serializer.data`: what the serializer reads to write a row as JSON.
    pub(super) fn shows(&mut self, form: Own, line: u32) {
        if !self.kinds.is_serializer(form.class) {
            return;
        }
        match self.kinds.method(Kind::Object(form), "to_representation") {
            Some(to) => self.step(to, line),
            None => self.shown(form, line, 0),
        }
    }

    /// The fields that a serializer shows by itself.
    pub(super) fn shown(&mut self, form: Own, line: u32, depth: usize) {
        if depth > 4 {
            return;
        }
        let model = self.kinds.form_model(form.class);
        for (name, call, own) in self.kinds.declared(form.class) {
            if call.of("write_only").is_some() {
                continue;
            }
            self.field_of(form, model, (name, call, own), line, depth);
        }
        let Some(model) = model else {
            return;
        };
        for name in self.kinds.model_fields(form.class) {
            match self.kinds.models.relation(model, name, false) {
                // The key of the other row is in this one.
                Some(own) if own.is_many => {
                    self.add(own.to, Read, line);
                    if let Some(between) = own.between {
                        self.add(between, Read, line);
                    }
                }
                Some(_) => {}
                None => self.value_of(model, name, line),
            }
        }
    }

    fn field_of(
        &mut self,
        form: Own,
        model: Option<usize>,
        (name, call, class): (&'r str, &'r Call, Id),
        line: u32,
        depth: usize,
    ) {
        let kind = call.callee.last();
        if kind == "SerializerMethodField" {
            let given = match call.at(0, "method_name") {
                Some(Ex::Text(own, _)) => own.clone(),
                _ => format!("get_{name}"),
            };
            if let Some(to) = self.kinds.method(Kind::Object(form), &given) {
                self.step(to, line);
            }
            return;
        }
        let Some(model) = model else {
            return;
        };
        let source = match call.of("source") {
            Some(Ex::Text(own, _)) if own == "*" => return,
            Some(Ex::Text(own, _)) => own.as_str(),
            _ => name,
        };
        let scope = super::super::classes::around(self.kinds.code, class);
        let inner = match self.kinds.of(&call.callee, scope, None) {
            Some(Kind::Class(own)) if self.kinds.is_serializer(own.class) => Some(own),
            _ => None,
        };
        let is_whole = inner.is_some() || OTHER.contains(&kind) || call.of("many").is_some();
        self.way(model, source, is_whole, line);
        if let Some(own) = inner {
            if self.kinds.is_open(own.class) {
                return;
            }
            match self.kinds.method(Kind::Object(own), "to_representation") {
                Some(to) => self.step(to, line),
                None => self.shown(own, line, depth + 1),
            }
        }
    }

    /// `shop.owner.name`: each row on the way. `is_whole` is true when the
    /// field needs the last row, not only its key.
    fn way(&mut self, mut model: usize, source: &str, is_whole: bool, line: u32) {
        let mut parts = source.split('.').peekable();
        while let Some(part) = parts.next() {
            let Some(own) = self.kinds.models.relation(model, part, false) else {
                self.value_of(model, part, line);
                return;
            };
            if is_whole || own.is_many || parts.peek().is_some() {
                self.add(own.to, Read, line);
            }
            if let Some(between) = own.between {
                self.add(between, Read, line);
            }
            model = own.to;
        }
    }

    /// A property or a method of the row.
    fn value_of(&mut self, model: usize, name: &str, line: u32) {
        if let Some(to) = self.kinds.method(Kind::Row(model), name) {
            self.step(to, line);
        }
    }

    /// The methods of a class of filters.
    pub(super) fn filter_set(&mut self, own: Own, line: u32) {
        self.asked(own.class, line);
        let declared = self.kinds.declared(own.class);
        let named: Vec<&str> = declared
            .iter()
            .filter_map(|(_, call, _)| match call.of("method") {
                Some(Ex::Text(name, _)) => Some(name.as_str()),
                _ => None,
            })
            .collect();
        let is =
            |name: &str| ["__init__", "filter_queryset"].contains(&name) || named.contains(&name);
        for to in self.kinds.methods(own, is) {
            self.step(to, line);
        }
    }
}
