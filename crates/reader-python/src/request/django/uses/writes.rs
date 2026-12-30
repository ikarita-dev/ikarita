//! The calls that change rows, and the functions of Django with a row.

use ikarita_model::TableAccess::{Read, Write};

use super::super::kinds::{Kind, PAIR};
use super::starts::JOINS;
use super::{REMOVES, Reader, SAVES};
use crate::request::code::Value;
use crate::request::outline::{Call, Ex};

const SAVED: [&str; 2] = ["pre_save", "post_save"];
const REMOVED: [&str; 2] = ["pre_delete", "post_delete"];

impl<'r> Reader<'_, 'r> {
    /// A new row, or new values of one: `save` of the model runs.
    pub(super) fn save(&mut self, model: usize, is_new: Option<bool>, line: u32) {
        self.add(model, Write, line);
        if let Some(to) = self.kinds.method(Kind::Row(model), "save") {
            self.step(to, line);
            self.fresh(to.0, Some(to.1), is_new, line);
        }
        self.heard(model, &SAVED, is_new, line);
    }

    fn heard(
        &mut self,
        model: usize,
        names: &'static [&'static str],
        is_new: Option<bool>,
        line: u32,
    ) {
        let kinds = self.kinds;
        let all = self.signals.sent(model, names);
        let all = all.filter(|(to, is_all)| !kinds.is_deaf(*to, model, *is_all, is_new));
        for (to, _) in all.collect::<Vec<_>>() {
            self.found.steps.insert((to, None, line));
            self.joined(to, model, line);
            self.fresh(to, None, is_new, line);
        }
    }

    fn remove(&mut self, model: usize, line: u32) {
        self.add(model, Write, line);
        if self.kinds.models.all[model].is_soft {
            return;
        }
        self.found.removed.insert((model, line));
        self.heard(model, &REMOVED, Some(false), line);
    }

    /// `row.delete()`: the method of the app is a step of its own.
    pub(super) fn removes(&mut self, model: usize, line: u32) {
        if let Some(to) = self.kinds.method(Kind::Row(model), "delete") {
            self.step(to, line);
        }
        self.remove(model, line);
    }

    pub(super) fn row(&mut self, model: usize, on: &'r Ex, name: &str, call: &'r Call) {
        let line = call.line;
        if SAVES.contains(&name) {
            let is_new = self.is_new(on);
            self.save(model, is_new, line);
        } else if REMOVES.contains(&name) {
            self.removes(model, line);
        } else if ["arefresh_from_db", "refresh_from_db"].contains(&name) {
            self.add(model, Read, line);
        }
    }

    /// A method of Django on a set; `on` is the set.
    pub(super) fn set(&mut self, model: usize, on: Option<&'r Ex>, name: &str, call: &'r Call) {
        let line = call.line;
        self.lookups(model, name, call);
        match name {
            "acreate" | "create" | "create_superuser" | "create_user" => {
                self.save(model, Some(true), line);
            }
            name if PAIR.contains(&name) => {
                self.add(model, Read, line);
                let is_new = (!name.contains("update")).then_some(true);
                self.save(model, is_new, line);
            }
            "abulk_create" | "abulk_update" | "aupdate" | "bulk_create" | "bulk_update"
            | "update" => self.add(model, Write, line),
            "adelete" | "delete" => self.remove(model, line),
            name if JOINS.contains(&name) => {
                // `channel.checks.add(check)`, but not `names.add(name)`.
                let Some(Ex::Field(row, field)) = on else {
                    return;
                };
                let Some(Kind::Row(row)) = self.of(row) else {
                    return;
                };
                let Some(own) = self.kinds.models.relation(row, field, false) else {
                    return;
                };
                let to = own.between.unwrap_or(own.to);
                self.add(to, Write, line);
                // It asks for the rows of now, to find the other ones.
                if ["aset", "set"].contains(&name) {
                    self.add(to, Read, line);
                }
                self.heard(to, &["m2m_changed"], Some(false), line);
            }
            _ => {}
        }
    }

    /// A row that the code does not say.
    pub(super) fn unknown(&mut self, on: &'r Ex, name: &str, call: &'r Call) {
        // `image.save(path)` and `file.delete(save=False)` are no rows.
        let is_row = (SAVES.contains(&name) || REMOVES.contains(&name))
            && call.args.is_empty()
            && call.of("save").is_none();
        if !is_row {
            return;
        }
        let known = self.kinds.code.value(on, self.scope, 0);
        let is_other = matches!(
            known,
            Some(
                Value::Lib(_)
                    | Value::Made(..)
                    | Value::File(_)
                    | Value::Class(_)
                    | Value::Object(_)
            )
        );
        if !is_other {
            self.found.open.insert(call.line);
        }
    }

    /// The functions of Django, and an object of a class of the app.
    pub(super) fn function(&mut self, call: &'r Call) {
        let line = call.line;
        // `login as auth_login`: the name of Django itself.
        let full = match self.kinds.code.value(&call.callee, self.scope, 0) {
            Some(Value::Lib(full)) if full.starts_with("django.") => full,
            _ => String::new(),
        };
        let name = full.rsplit('.').next().unwrap_or_default();
        if ["aget_object_or_404", "get_list_or_404", "get_object_or_404"].contains(&name)
            && let Some(first) = call.args.first()
            && let Some(kind @ (Kind::Model(model) | Kind::Set(model))) = self.of(first)
        {
            // A set has its own start.
            if kind == Kind::Model(model) {
                self.add(model, Read, line);
            }
            self.lookups(model, "get", call);
        }
        if ["aauthenticate", "alogin", "authenticate", "login"].contains(&name)
            && full.starts_with("django.contrib.auth.")
        {
            // Django writes the time of the last login.
            let access = if name.ends_with("login") { Write } else { Read };
            self.add(self.kinds.models.user, access, line);
        }
        if let Some(Kind::Class(own)) = self.of(&call.callee) {
            let before = self.held;
            self.held = self.row_of(call);
            self.started(own, line);
            if !self.has_own_data(call) {
                self.made(own, line);
            }
            self.held = before;
        }
        let Some(Value::Function(to)) = self.kinds.code.value(&call.callee, self.scope, 0) else {
            return;
        };
        // A function inside the method has the same `self`.
        let is_inside = matches!(call.callee, Ex::Name(_))
            && self.kinds.inside(to) == self.kinds.inside(self.scope);
        let own = self.own.filter(|_| is_inside);
        if own.is_some() || self.plain {
            self.found.steps.insert((to, own, line));
        }
        if self.kinds.code.function(to).class.is_none() {
            self.flags(to, own, Some(call), line);
            self.given(to, own, Some(call), line);
        }
    }
}
