//! The class of each object that a method uses, so that a step goes to the method that the code calls and not to all methods of the next class (33b, "Release C").

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::Stop;

use super::stations::is_model;
use super::steps::{Code, Steps};
use crate::cake;
use crate::parse::{Convention, SiteKind};

impl Code<'_> {
    /// The names that CakePHP makes a class of, with the class.
    pub(super) fn conventions(&self) -> impl Iterator<Item = (&Convention, String)> {
        let words = self.file.conventions.iter();
        words.filter_map(|word| {
            let apps = &self.context.run.apps;
            Some((word, cake::class_of(apps, self.at, self.file, word)?))
        })
    }

    pub(super) fn objects(&self) -> BTreeMap<String, String> {
        let mut all = BTreeMap::new();
        for (word, class) in self.conventions() {
            let last = word.word.rsplit('.').next().unwrap_or_default();
            all.insert(format!("${}", last.to_ascii_lowercase()), class);
        }
        let bases = self.bases.iter();
        let bases = bases.filter_map(|path| self.context.files.code(path));
        for file in [self.file].into_iter().chain(bases) {
            for (name, class) in &file.inside.holds {
                all.entry(format!("${name}")).or_insert(class.clone());
            }
            for (name, class) in &file.inside.returns {
                all.entry(format!("(){name}")).or_insert(class.clone());
            }
        }
        all
    }

    /// The class and the method of a call site.
    pub(super) fn call<'s>(&'s self, site: &'s str) -> Option<(&'s str, &'s str)> {
        let (object, method) = site.split_once('>')?;
        let known = object.starts_with(['$', '(']);
        let class = if known {
            self.objects.get(object)?.as_str()
        } else {
            object
        };
        Some((class, method))
    }

    /// A class whose object a property holds: the methods that use the
    /// property reach it, and with none each method does.
    pub(super) fn held(
        &self,
        (from, for_all): (&Stop, bool),
        properties: &BTreeSet<&str>,
        class: (&str, bool),
        steps: &mut Steps,
    ) {
        let users: BTreeSet<&str> = properties
            .iter()
            .filter(|_| for_all)
            .flat_map(|property| self.users(property))
            .collect();
        if users.is_empty() {
            // A method of a class below can use the property.
            let sure = properties.is_empty() || !for_all;
            self.to(from, class, sure, steps);
        }
        for member in users {
            self.to(
                &Stop::member(self.path, member),
                (class.0, false),
                true,
                steps,
            );
        }
    }

    /// The step to a class. With `whole` each method of it can run, but
    /// only when no call says which one does.
    pub(super) fn to(
        &self,
        from: &Stop,
        (class, whole): (&str, bool),
        sure: bool,
        steps: &mut Steps,
    ) {
        let Some(to) = self.file_of(class) else {
            return;
        };
        let mut members = self.file.inside.members.iter();
        let member = members.find(|member| Some(&member.name) == from.member.as_ref());
        let called = member.is_some_and(|member| {
            let mut calls = member
                .names
                .iter()
                .filter(|(kind, _)| *kind == SiteKind::Call);
            calls.any(|(_, site)| self.call(site).is_some_and(|(own, _)| own == class))
        });
        let to = if whole && !called {
            Stop::file(&to)
        } else {
            Stop::member(&to, "")
        };
        steps.add(from.clone(), to, sure);
    }

    /// The file of a class that the steps follow.
    pub(super) fn file_of(&self, class: &str) -> Option<String> {
        let context = self.context;
        let to = context.classes.file(self.at, class)?;
        // The relations between the tables would join each page with each
        // table (D788); only the row of a table goes with it.
        let model = self.model && is_model(context.files, context.classes, self.at, &to);
        (!model || to.contains("/Entity/")).then_some(to)
    }
}
