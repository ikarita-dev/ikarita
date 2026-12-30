//! What Django and its REST framework do by themselves in a view that is a
//! class (33m, D1155): the methods that they call, and the rows that they read
//! and write.

use ikarita_model::TableAccess::Read;

use super::super::classes::{Own, around};
use super::super::kinds::{Kind, Kinds};
use super::super::signals::Signals;
use super::calls::{
    Does::{Allows, Check, Filters, Form, Remove, Rows, Runs, Save, Shows},
    is_rest, of_django, of_rest,
};
use super::{Reader, Uses};
use crate::request::code::{Id, Value};
use crate::request::outline::{Bind, Ex};

/// The methods that run before the one of the request.
const FIRST: &[&str] = &[
    "setup",
    "dispatch",
    "test_func",
    "has_permission",
    "get_permission_required",
];
const FIRST_OF_REST: &[&str] = &[
    "setup",
    "dispatch",
    "initial",
    "get_authenticators",
    "get_permissions",
    "check_permissions",
    "get_throttles",
    "finalize_response",
];

/// The methods of the classes that a view of the REST framework names, and of
/// the ones of the settings.
const ASKS: [&str; 5] = [
    "allow_request",
    "authenticate",
    "authenticate_credentials",
    "get_model",
    "has_permission",
];

const SIGNS_IN: [&str; 2] = ["authenticate", "authenticate_credentials"];
const ALLOWS: [&str; 1] = ["has_permission"];

/// What a function that answers many methods does for one of them.
pub(in crate::request::django) fn answer(
    kinds: &Kinds<'_, '_>,
    signals: &Signals,
    to: Id,
    verb: &str,
) -> Uses {
    let mut reader = Reader::new(kinds, signals, to, None);
    let line = kinds.code.function(to).line;
    reader.found.steps.insert((to, None, line));
    reader.answers(to, verb, line);
    reader.whole()
}

/// What a view that is a class does for one method, or for one action.
pub(in crate::request::django) fn view(
    kinds: &Kinds<'_, '_>,
    signals: &Signals,
    class: Id,
    (does, verb): (&str, &str),
) -> Uses {
    let own = kinds.acting(class, does, verb);
    let scope = around(kinds.code, class);
    let mut reader = Reader::new(kinds, signals, scope, Some(own));
    let line = kinds.code.class(class).line;
    if !kinds.is_view(class) {
        // A feed, or an object that is a view.
        let is_feed = kinds.classes.line(kinds.code, class).ends(&["Feed"]);
        let all = kinds.methods(own, |name| is_feed || name == "__call__");
        all.into_iter().for_each(|to| reader.step(to, line));
        return reader.found;
    }
    let of = kinds.classes.line(kinds.code, class);
    if of.ends(&[
        "LoginRequiredMixin",
        "PermissionRequiredMixin",
        "UserPassesTestMixin",
    ]) {
        reader.add(kinds.models.user, Read, line);
    }
    let first = if is_rest(&of) {
        reader.asks(own, line);
        FIRST_OF_REST
    } else {
        FIRST
    };
    for name in first {
        if let Some(to) = kinds.method(Kind::Object(own), name) {
            reader.step(to, line);
        }
    }
    let all: &[&str] = match does {
        // The map does not know the methods of the view.
        "any" => &["get", "post"],
        does => &[does],
    };
    all.iter().for_each(|does| reader.runs(own, does, line));
    reader.whole()
}

impl<'r> Reader<'_, 'r> {
    /// A method of the view: the one of the app, else what Django does.
    fn runs(&mut self, own: Own, name: &str, line: u32) {
        match self.kinds.method(Kind::Object(own), name) {
            Some(to) => self.step(to, line),
            None => self.built(own, name, line),
        }
    }

    /// What the method of Django with this name does.
    pub(super) fn built(&mut self, own: Own, name: &str, line: u32) {
        let of = self.kinds.classes.line(self.kinds.code, own.class);
        let before = self.held;
        if of.ends(&["CreateView"]) || name.ends_with("create") {
            self.held = Some(false);
        } else if of.ends(&["UpdateView"]) || name.ends_with("update") {
            self.held = Some(true);
        }
        let all = match is_rest(&of) {
            true => of_rest(&of, name),
            false => of_django(&of, name),
        };
        for does in all {
            match does {
                Runs(names) => names.iter().for_each(|name| self.runs(own, name, line)),
                Rows => self.rows(own, line),
                Form => {
                    if !self.kinds.forms_of(own).0.is_empty() {
                        self.forms(own, |own, form| {
                            own.started(form, line);
                            own.made(form, line);
                        });
                    } else if let Some(model) = self.kinds.model_of(own) {
                        let names = self.kinds.of_view_fields(own.class, model);
                        self.choices(model, &names, line);
                    }
                }
                Check => self.forms(own, |own, form| own.checked(form, line)),
                Save => self.save_of(own, name, line),
                Remove => {
                    if let Some(model) = self.kinds.model_of(own) {
                        self.removes(model, line);
                    }
                }
                Shows => self.forms(own, |own, form| own.shows(form, line)),
                Filters => self.filters(own, line),
                Allows => {
                    for to in self.named(own, "permission_classes") {
                        self.first_of(to, &["has_object_permission"], line);
                    }
                }
            }
        }
        self.held = before;
    }

    /// What each form of the view does. When a value of the request chooses the
    /// form, the address can use each one; the ones of another action are not
    /// in the list.
    fn forms(&mut self, own: Own, does: impl Fn(&mut Self, Own)) {
        if let (all, true) = self.kinds.forms_of(own) {
            self.giving(own, |own| all.into_iter().for_each(|form| does(own, form)));
        }
    }

    /// `queryset = Item.objects.select_related("shop")`, else `model = Item`.
    fn rows(&mut self, own: Own, line: u32) {
        if let Some((ex, scope)) = self.kinds.value_of(own.class, "queryset") {
            let mut inner = Reader::new(self.kinds, self.signals, scope, None);
            inner.read(ex, line, None);
            let Uses { tables, steps, .. } = inner.found;
            let tables = tables.into_iter().map(|own| (own.0, own.1, line));
            self.found.tables.extend(tables);
            let steps = steps.into_iter().map(|own| (own.0, own.1, line));
            self.found.steps.extend(steps);
        } else if let Some(Kind::Model(model)) = self.kinds.of_field(own.class, "model") {
            self.start(model, None, line, None);
        }
    }

    /// The save of the form or of the serializer of the view.
    fn save_of(&mut self, own: Own, name: &str, line: u32) {
        let of = self.kinds.classes.line(self.kinds.code, own.class);
        let new = if name.ends_with("create") || of.ends(&["CreateView"]) {
            Some("create")
        } else {
            (name.ends_with("update") || of.ends(&["UpdateView"])).then_some("update")
        };
        let is_new = new.map(|new| new == "create");
        if let Some(form) = self.kinds.form_of(own) {
            self.giving(own, |own| own.saves(form, new, line));
        } else if let Some(model) = self.kinds.saved(own) {
            self.save(model, is_new, line);
        } else if self.kinds.value_of(own.class, "fields").is_some()
            && let Some(model) = self.kinds.model_of(own)
        {
            self.save(model, is_new, line);
            let names = self.kinds.of_view_fields(own.class, model);
            self.chosen_rows(model, &names, line);
        }
    }

    /// The classes in a list of the view: `permission_classes = [IsOwner]`.
    fn named(&self, own: Own, field: &str) -> Vec<Own> {
        let Some((ex, scope)) = self.kinds.value_of(own.class, field) else {
            return Vec::new();
        };
        let all = match ex {
            Ex::List(all) | Ex::Many(all) => all.iter().collect(),
            ex => vec![ex],
        };
        let kinds = all.into_iter().map(|ex| self.kinds.of(ex, scope, None));
        kinds
            .filter_map(|kind| match kind? {
                Kind::Class(own) | Kind::Object(own) => Some(own),
                _ => None,
            })
            .collect()
    }

    fn first_of(&mut self, own: Own, names: &[&str], line: u32) {
        for name in names {
            if let Some(to) = self.kinds.method(Kind::Object(own), name) {
                self.step(to, line);
            }
        }
    }

    fn filters(&mut self, own: Own, line: u32) {
        for to in self.named(own, "filter_backends") {
            self.first_of(to, &["filter_queryset"], line);
        }
        for to in self.named(own, "pagination_class") {
            self.first_of(to, &["paginate_queryset", "get_paginated_response"], line);
        }
        for to in self.named(own, "filterset_class") {
            self.filter_set(to, line);
        }
    }

    /// The classes that say who the user is, and what this one can do.
    fn asks(&mut self, own: Own, line: u32) {
        let mut all = self.named(own, "permission_classes");
        all.extend(self.named(own, "throttle_classes"));
        let is_own = |name: &str| self.kinds.value_of(own.class, name).is_some();
        if is_own("authentication_classes") {
            all.extend(self.named(own, "authentication_classes"));
        } else {
            all.extend(self.of_settings(&SIGNS_IN));
        }
        if !is_own("permission_classes") {
            all.extend(self.of_settings(&ALLOWS));
        }
        for to in all {
            self.first_of(to, &ASKS, line);
        }
    }

    /// The classes of the repository that `REST_FRAMEWORK` of the settings
    /// names, with this method.
    fn of_settings(&self, methods: &[&str]) -> Vec<Own> {
        let all = self.kinds.settings.get_or_init(|| self.settings());
        let has = |own: Own, name: &str| self.kinds.method(Kind::Object(own), name).is_some();
        let all = all.iter().map(|class| Own::of(*class));
        all.filter(|own| methods.iter().any(|name| has(*own, name)))
            .collect()
    }

    fn settings(&self) -> Vec<Id> {
        let code = self.kinds.code;
        let mut names = Vec::new();
        for (file, outline) in code.outlines.iter().enumerate() {
            for (name, bind) in &outline.functions[0].binds {
                if name == "REST_FRAMEWORK"
                    && let Bind::Value(Some(ex), _) = bind
                {
                    self.kinds.texts(ex, Id { file, at: 0 }, 0, &mut names);
                }
            }
        }
        let classes = names
            .into_iter()
            .filter_map(|name| match code.at_text(name)? {
                Value::Class(class) => Some(class),
                _ => None,
            });
        classes.collect()
    }

    /// The token and the user that the REST framework itself reads.
    pub(super) fn token(&mut self, own: Own, line: u32) {
        let of = self.kinds.classes.line(self.kinds.code, own.class);
        if !of.ends(&["TokenAuthentication"]) {
            return;
        }
        let models = self.kinds.models;
        let model = match self.kinds.of_field(own.class, "model") {
            Some(Kind::Model(model)) => Some(model),
            _ => models.outside("rest_framework.authtoken.models.Token"),
        };
        for model in model.into_iter().chain([models.user]) {
            self.add(model, Read, line);
        }
    }

    /// The decorators of a view that is a function of the REST framework.
    pub(super) fn api_view(&mut self, line: u32) {
        for names in [&SIGNS_IN[..], &ALLOWS] {
            for to in self.of_settings(names) {
                self.first_of(to, &ASKS, line);
            }
        }
    }
}
