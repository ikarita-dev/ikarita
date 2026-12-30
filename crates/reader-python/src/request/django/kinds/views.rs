//! The values that Django puts in a view, in a form and in a serializer:
//! `self.object`, `self.get_queryset()`, the `serializer` of `perform_create`.

use super::super::classes::{Own, around};
use super::{Kind, Kinds};
use crate::request::code::Id;
use crate::request::outline::{Bind, Ex};

/// The fields and the methods that name the class of a form.
const FORMS: [(&str, &str); 2] = [
    ("get_form_class", "form_class"),
    ("get_serializer_class", "serializer_class"),
];

impl<'r> Kinds<'_, 'r> {
    pub(in crate::request::django) fn is_view(&self, class: Id) -> bool {
        let line = self.classes.line(self.code, class);
        line.outside.iter().any(|full| {
            let name = full.rsplit('.').next().unwrap_or_default();
            name.ends_with("View") || name.ends_with("ViewSet") || full.contains(".mixins.")
        })
    }

    /// The kind of a field of the class: `queryset = Item.objects.all()`, also
    /// when `__init__` gives the value.
    pub(in crate::request::django) fn of_field(&self, class: Id, name: &str) -> Option<Kind> {
        self.member(Own::of(class), name, 0)
    }

    /// The value of a field of the class, and the code around it.
    pub(in crate::request::django) fn value_of(
        &self,
        class: Id,
        name: &str,
    ) -> Option<(&'r Ex, Id)> {
        match self.classes.field(self.code, class, name)? {
            (Bind::Value(Some(ex), _), own) => Some((ex, around(self.code, own))),
            _ => None,
        }
    }

    /// The model of the rows of a view.
    pub(in crate::request::django) fn model_of(&self, own: Own) -> Option<usize> {
        if let Some(known) = self.views.borrow().get(&own) {
            return *known;
        }
        self.views.borrow_mut().insert(own, None);
        let model = |kind: Option<Kind>| match kind? {
            Kind::Model(model) | Kind::Set(model) | Kind::Row(model) => Some(model),
            _ => None,
        };
        let given = |name: &str| {
            let to = self.classes.method(self.code, own.class, name)?;
            model(self.result(to, Some(own), 0))
        };
        let found = model(self.of_field(own.class, "model"))
            .or_else(|| model(self.of_field(own.class, "queryset")))
            .or_else(|| given("get_queryset"))
            .or_else(|| given("get_object"))
            .or_else(|| self.saved(own));
        self.views.borrow_mut().insert(own, found);
        found
    }

    /// The model that all the forms of a view have.
    pub(in crate::request::django) fn saved(&self, own: Own) -> Option<usize> {
        let (all, is_whole) = self.forms_of(own);
        let mut models = all.iter().map(|own| self.form_model(own.class));
        let first = models.next()??;
        (is_whole && models.all(|own| own == Some(first))).then_some(first)
    }

    /// The only form of a view.
    pub(in crate::request::django) fn form_of(&self, own: Own) -> Option<Own> {
        match self.forms_of(own) {
            (all, true) if all.len() == 1 => all.first().copied(),
            _ => None,
        }
    }

    /// The classes of the forms of a view; false when the code can give another
    /// one.
    pub(in crate::request::django) fn forms_of(&self, own: Own) -> (Vec<Own>, bool) {
        let (mut found, mut is_whole) = (Vec::new(), true);
        for (method, field) in FORMS {
            let of_field = || self.of_field(own.class, field);
            let to = self.classes.method(self.code, own.class, method);
            let kinds: Vec<Option<Kind>> = match to {
                Some(to) => {
                    let gives = self.gives_of(to, own).into_iter();
                    gives.map(|ex| self.form_in(ex, to, own, field)).collect()
                }
                None if self.value_of(own.class, field).is_some() => vec![of_field()],
                None => Vec::new(),
            };
            for kind in kinds {
                match kind {
                    Some(Kind::Class(own)) if !found.contains(&own) => found.push(own),
                    Some(Kind::Class(_)) => {}
                    _ => is_whole = false,
                }
            }
        }
        (found, is_whole)
    }

    /// The values that a method can give for the action of the view:
    /// `if self.action == "retrieve": return PageSerializer`.
    fn gives_of(&self, to: Id, own: Own) -> Vec<&'r Ex> {
        let function = self.code.function(to);
        let mut off = Vec::new();
        if own.act.is_some() {
            off = self.not_run(to, Some(own));
            off.retain(|own| own.is_action() || own.is_method());
        }
        let all = function.gives.iter().zip(&function.given_at);
        all.filter(|(_, line)| !off.iter().any(|own| own.has(**line)))
            .map(|(ex, _)| ex)
            .collect()
    }

    /// What `get_serializer_class` gives, also with `super()`.
    fn form_in(&self, ex: &'r Ex, to: Id, own: Own, field: &str) -> Option<Kind> {
        if let Ex::Call(call) = ex
            && let Ex::Field(on, name) = &call.callee
            && super::is_super(on)
            && FORMS.iter().any(|own| own.0 == name)
        {
            return self.of_field(own.class, field);
        }
        self.deep(ex, to, Some(own), 0)
    }

    /// What a method of Django gives in a view.
    pub(super) fn of_view(&self, own: Own, name: &str) -> Option<Kind> {
        if !self.is_view(own.class) {
            return None;
        }
        match name {
            "get_object" | "object" => self.model_of(own).map(Kind::Row),
            "filter_queryset" | "get_queryset" | "object_list" | "paginate_queryset" => {
                self.model_of(own).map(Kind::Set)
            }
            "get_form" | "get_serializer" => self.form_of(own).map(Kind::Object),
            "request" => Some(Kind::Request),
            _ => None,
        }
    }

    /// The value that Django gives to a parameter of a method.
    pub(super) fn handed(&self, function: Id, place: usize, own: Option<Own>) -> Option<Kind> {
        let class = self.inside(function)?;
        if place == 0 || self.code.function(function).class != Some(class.at) {
            return None;
        }
        let own = own.or_else(|| self.only(class))?;
        let name = self.code.function(function).name.as_str();
        let name = name.rsplit('.').next().unwrap_or_default();
        if self.is_view(own.class) {
            return match (name, place) {
                ("form_invalid" | "form_valid" | "perform_create" | "perform_update", 1) => {
                    self.form_of(own).map(Kind::Object)
                }
                ("perform_destroy", 1) => self.model_of(own).map(Kind::Row),
                ("filter_queryset", 1) => self.model_of(own).map(Kind::Set),
                _ => None,
            };
        }
        if self.is_filter(own.class) {
            let is_rows = self.code.function(function).parameters[place].name == "queryset";
            return is_rows.then(|| self.meta_model(own.class).map(Kind::Set))?;
        }
        let is_row = matches!(name, "to_representation" | "update") || name.starts_with("get_");
        (is_row && place == 1 && self.is_serializer(own.class))
            .then(|| self.form_model(own.class).map(Kind::Row))?
    }

    /// `self.cleaned_data["shop"]`: the row that a person chose in the form.
    pub(super) fn chosen(
        &self,
        on: &'r Ex,
        key: Option<&'r Ex>,
        scope: Id,
        own: Option<Own>,
    ) -> Option<Kind> {
        let Ex::Text(key, _) = key? else {
            return None;
        };
        if on.last() == "context" && key == "request" {
            return Some(Kind::Request);
        }
        if !matches!(on.last(), "cleaned_data" | "validated_data") {
            return None;
        }
        let form = match on {
            Ex::Field(on, _) => match self.deep(on, scope, own, 0)? {
                Kind::Object(form) => form,
                _ => return None,
            },
            _ => self.own(scope, own)?,
        };
        let own = self
            .models
            .relation(self.form_model(form.class)?, key, false)?;
        Some(match own.is_many {
            true => Kind::Set(own.to),
            false => Kind::Row(own.to),
        })
    }
}
