//! The forms of Django, the serializers of its REST framework and the filters
//! of `django_filters`: the model of their `Meta`, their fields, and the
//! methods that a check runs.

use super::super::code::Id;
use super::super::outline::{Bind, Call, Ex};
use super::classes::{Own, around};
use super::kinds::{Kind, Kinds};

/// The packages with forms and serializers.
const PACKAGES: [&str; 6] = [
    "crispy_forms.",
    "django.contrib.auth.forms.",
    "django.forms.",
    "modelcluster.forms.",
    "rest_framework.serializers.",
    "wagtail.",
];

/// The starts of the methods that `is_valid()` runs.
const CHECKS: [&str; 4] = ["clean", "full_clean", "to_internal_value", "validate"];

/// The methods that choose the fields when the code runs.
const OPEN: [&str; 4] = ["__init__", "__new__", "fields", "get_fields"];

impl<'r> Kinds<'_, 'r> {
    pub(super) fn is_form(&self, class: Id) -> bool {
        let line = self.classes.line(self.code, class);
        line.outside.iter().any(|full| {
            let is_named = full.ends_with("Form") || full.ends_with("Serializer");
            is_named && PACKAGES.iter().any(|own| full.starts_with(own))
        })
    }

    pub(super) fn is_serializer(&self, class: Id) -> bool {
        let line = self.classes.line(self.code, class);
        self.is_form(class) && line.ends(&["Serializer"])
    }

    pub(super) fn is_filter(&self, class: Id) -> bool {
        self.classes.line(self.code, class).ends(&["FilterSet"])
    }

    /// The model of `class Meta` of a form or of a serializer.
    pub(super) fn form_model(&self, class: Id) -> Option<usize> {
        self.is_form(class).then(|| self.meta_model(class))?
    }

    pub(super) fn meta_model(&self, class: Id) -> Option<usize> {
        let (ex, scope) = self.of_meta(class, "model")?;
        self.models.named(self.code, ex, scope, None)
    }

    /// A value of `class Meta`, and the code around it.
    fn of_meta(&self, class: Id, name: &str) -> Option<(&'r Ex, Id)> {
        let (Bind::Class(at), own) = self.classes.field(self.code, class, "Meta")? else {
            return None;
        };
        let meta = Id {
            file: own.file,
            at: *at,
        };
        match self.classes.field(self.code, meta, name)? {
            (Bind::Value(Some(ex), _), own) => Some((ex, around(self.code, own))),
            _ => None,
        }
    }

    /// True for a form whose fields can change when the code runs.
    pub(super) fn is_open(&self, class: Id) -> bool {
        let has = |name: &str| self.classes.method(self.code, class, name).is_some();
        OPEN.iter().any(|name| has(name))
    }

    /// The fields that the body of a form writes: `shop = ShopSerializer()`,
    /// each with the class that has it. A serializer shows the ones of a base
    /// only when `fields` names them.
    pub(super) fn declared(&self, class: Id) -> Vec<(&'r str, &'r Call, Id)> {
        let line = self.classes.line(self.code, class);
        let mut found: Vec<(&'r str, &'r Call, Id)> = Vec::new();
        for own in &line.own {
            for (name, bind) in &self.code.class(*own).fields {
                if let Bind::Value(Some(Ex::Call(call)), _) = bind
                    && !found.iter().any(|known| known.0 == name)
                {
                    found.push((name, call, *own));
                }
            }
        }
        if self.is_serializer(class)
            && let Some(named) = self.meta_texts(class, "fields")
            && named != ["__all__"]
        {
            found.retain(|(name, _, own)| *own == class || named.contains(name));
        }
        found
    }

    /// The fixed texts of a list of `class Meta`.
    fn meta_texts(&self, class: Id, name: &str) -> Option<Vec<&'r str>> {
        let (ex, scope) = self.of_meta(class, name)?;
        let mut found = Vec::new();
        self.texts(ex, scope, 0, &mut found);
        Some(found)
    }

    /// The names of `fields` of `Meta` that the body does not write.
    pub(super) fn model_fields(&self, class: Id) -> Vec<&'r str> {
        let Some(model) = self.form_model(class) else {
            return Vec::new();
        };
        let list = |name: &str| self.meta_texts(class, name);
        let mut found = self.fields(model, list("fields"), &list("exclude"));
        let declared = self.declared(class);
        found.retain(|own| !declared.iter().any(|known| known.0 == *own));
        found
    }

    /// The fields of the body that a request can fill, when `Meta` names them
    /// too: `save()` writes the rows that they join. A serializer inside
    /// another one needs code of the app for it.
    pub(super) fn given_fields(&self, class: Id) -> Vec<&'r str> {
        let named = self.meta_texts(class, "fields").unwrap_or_default();
        let is_all = named == ["__all__"];
        let mut found = self.declared(class);
        found.retain(|(name, call, own)| {
            let scope = around(self.code, *own);
            let is_inner = || {
                matches!(self.of(&call.callee, scope, None),
                    Some(Kind::Class(own)) if self.is_serializer(own.class))
            };
            (is_all || named.contains(name)) && call.of("read_only").is_none() && !is_inner()
        });
        let of = |(name, call, _): (&'r str, &'r Call, Id)| match call.of("source") {
            Some(Ex::Text(own, _)) => own.as_str(),
            _ => name,
        };
        found.into_iter().map(of).collect()
    }

    /// True when a person writes the tags as words: a field of the package,
    /// or the one that a form of Django makes by itself.
    pub(super) fn takes_words(&self, class: Id, name: &str) -> bool {
        let declared = self.declared(class);
        match declared.iter().find(|own| own.0 == name) {
            Some((_, call, _)) => {
                ["TagField", "TagListSerializerField"].contains(&call.callee.last())
            }
            None => !self.is_serializer(class),
        }
    }

    /// The names of the fields: a list, or each relation of the model.
    fn fields(
        &self,
        model: usize,
        named: Option<Vec<&'r str>>,
        without: &Option<Vec<&'r str>>,
    ) -> Vec<&'r str> {
        let is_all = named
            .as_ref()
            .map_or(without.is_some(), |own| own == &["__all__"]);
        if !is_all {
            return named.unwrap_or_default();
        }
        let all = self.models.relations(model);
        let is_out = |own: &str| without.iter().flatten().any(|known| *known == own);
        all.filter(|own| !is_out(own)).collect()
    }

    /// The fields that `fields = […]` of a view gives to the form that Django
    /// makes for it.
    pub(super) fn of_view_fields(&self, class: Id, model: usize) -> Vec<&'r str> {
        let Some((ex, scope)) = self.value_of(class, "fields") else {
            return Vec::new();
        };
        let mut found = Vec::new();
        self.texts(ex, scope, 0, &mut found);
        self.fields(model, Some(found), &None)
    }

    /// The fixed texts of a list, also of a list that it names.
    pub(super) fn texts(&self, ex: &'r Ex, scope: Id, depth: usize, found: &mut Vec<&'r str>) {
        if depth > 6 {
            return;
        }
        match ex {
            Ex::Text(text, _) => found.push(text),
            Ex::Name(_) | Ex::Field(..) => {
                use super::super::code::{Bound, Value};
                if let Some(Value::Bound(Bound {
                    value: Some(own),
                    scope,
                    each: false,
                    ..
                })) = self.code.value(ex, scope, 0)
                {
                    self.texts(own, scope, depth + 1, found);
                }
            }
            Ex::Call(_) | Ex::Index(..) | Ex::Hole => {}
            ex => {
                for ex in ex.inner() {
                    self.texts(ex, scope, depth + 1, found);
                }
            }
        }
    }

    /// The methods of the app that the check of new data runs.
    pub(super) fn checks(&self, own: Own) -> Vec<(Id, Own)> {
        self.methods(own, |name| CHECKS.iter().any(|own| name.starts_with(own)))
    }

    /// The methods of an object with such a name, each one as Python finds it.
    pub(super) fn methods(&self, own: Own, is: impl Fn(&str) -> bool) -> Vec<(Id, Own)> {
        let line = self.classes.line(self.code, own.class);
        let fields = line
            .own
            .iter()
            .flat_map(|class| &self.code.class(*class).fields);
        let names = fields.filter(|(name, bind)| matches!(bind, Bind::Function(_)) && is(name));
        let mut found: Vec<Id> = names
            .filter_map(|(name, _)| self.classes.method(self.code, own.class, name))
            .collect();
        found.sort();
        found.dedup();
        found.into_iter().map(|to| (to, own)).collect()
    }
}
