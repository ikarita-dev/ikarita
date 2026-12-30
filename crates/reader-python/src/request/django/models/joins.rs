//! The fields of a model: its columns, its relations, the other side of each
//! one, and its managers.

use super::super::super::orm::written;
use super::super::classes::{Classes, around, class_of};
use super::{Column, How, Model, Models, Relation, call_of, last, text_of};
use crate::request::code::{Code, Id};
use crate::request::outline::{Call, Ex};

/// A relation whose model is not looked up yet.
struct Field<'r> {
    name: &'r str,
    call: &'r Call,
    how: How,
    /// The class of the package, also for a field with a class of the app.
    kind: String,
    class: Id,
}

/// The kind of a field of a relation, by the name of its class.
fn how(name: &str) -> Option<How> {
    Some(match name {
        "ForeignKey" | "ParentalKey" | "TreeForeignKey" => How::Key,
        "OneToOneField" => How::One,
        "ManyToManyField"
        | "ParentalManyToManyField"
        | "TaggableManager"
        | "TreeManyToManyField" => How::Both,
        "GenericRelation" => How::Generic,
        _ => return None,
    })
}

/// The names of the class of a field: its own one, and the ones above it.
fn names<'r>(code: &Code<'r>, classes: &Classes, call: &'r Call, scope: Id) -> Vec<String> {
    let mut found = vec![call.callee.last().to_owned()];
    if let Some(class) = class_of(code, &call.callee, scope, 0) {
        let line = classes.line(code, class);
        found.extend(line.outside.iter().map(|own| last(own).to_owned()));
    }
    found
}

/// The managers of a field: `Rows.as_manager()`, `Manager.from_queryset(Rows)()`.
fn managers<'r>(code: &Code<'r>, classes: &Classes, call: &'r Call, scope: Id) -> Option<Vec<Id>> {
    let is_known = ["as_manager", "from_queryset", "Manager"].contains(&call.callee.last());
    let mut found = Vec::new();
    let mut front = vec![&call.callee];
    while let Some(ex) = front.pop() {
        front.extend(ex.inner());
        if let Ex::Name(_) | Ex::Field(..) = ex
            && let Some(class) = class_of(code, ex, scope, 0)
            && is_rows(code, classes, class)
            && !found.contains(&class)
        {
            found.push(class);
        }
    }
    (is_known || !found.is_empty() || call.callee.last().ends_with("Manager")).then_some(found)
}

/// True for a class of a manager or of a queryset.
fn is_rows(code: &Code<'_>, classes: &Classes, class: Id) -> bool {
    classes.line(code, class).ends(&["Manager", "QuerySet"])
}

impl<'r> Models<'r> {
    pub(super) fn join(&mut self, code: &Code<'r>, classes: &Classes) {
        let mut fields: Vec<Vec<Field<'r>>> = Vec::new();
        for at in 0..self.own {
            fields.push(self.fields(code, classes, at));
        }
        // A proxy has the table of its base.
        for at in 0..self.own {
            if self.all[at].is_proxy
                && let Some(base) = self.all[at].parents.first()
            {
                self.all[at].table = self.all[*base].table.clone();
            }
        }
        for (at, fields) in fields.into_iter().enumerate() {
            for field in fields {
                self.relate(code, classes, at, &field);
            }
        }
        self.groups(code, classes);
        for at in (0..self.own).chain([self.user]) {
            for place in 0..self.all[at].relations.len() {
                self.turn(at, place);
            }
        }
    }

    /// The groups and the permissions that Django gives to each user.
    fn groups(&mut self, code: &Code<'r>, classes: &Classes) {
        let at = self.user;
        let class = self.all[at].class;
        let has = class.is_none_or(|class| {
            let line = classes.line(code, class);
            line.ends(&["AbstractUser", "PermissionsMixin"])
        });
        if !has {
            return;
        }
        for (name, full) in [
            ("groups", "django.contrib.auth.models.Group"),
            ("user_permissions", "django.contrib.auth.models.Permission"),
        ] {
            let Some(to) = self.outside(full) else {
                continue;
            };
            let table = format!("{}_{name}", self.all[at].table);
            let line = self.all[at].line;
            let mut model = self.between(table, at, to, line);
            model.is_outside = class.is_none();
            let between = Some(self.all.len());
            self.all.push(model);
            self.all[at].relations.push(Relation {
                name,
                how: How::Both,
                to,
                between,
                class: class.unwrap_or(Id { file: 0, at: 0 }),
                line,
                on_delete: String::new(),
                related: Some("user_set".to_owned()),
                asked: Some("user".to_owned()),
                is_tags: false,
            });
        }
    }

    /// The columns and the managers of a model; it gives its relations.
    fn fields(&mut self, code: &Code<'r>, classes: &Classes, at: usize) -> Vec<Field<'r>> {
        let Some(class) = self.all[at].class else {
            return Vec::new();
        };
        let line = classes.line(code, class);
        let mut found: Vec<Field<'r>> = Vec::new();
        let mut parents = Vec::new();
        for own in line.own.iter().rev() {
            // The columns of a model above it are in the table of that one.
            let above = self.by_class.get(own).copied().filter(|own| *own != at);
            if let Some(above) = above {
                parents.insert(0, above);
            }
            let scope = around(code, *own);
            for (name, bind) in &code.class(*own).fields {
                let Some(call) = call_of(bind) else {
                    // `owner = None` takes the field of a base away.
                    found.retain(|own| own.name != name);
                    continue;
                };
                let names = names(code, classes, call, scope);
                if let Some((kind, how)) = names.iter().find_map(|name| Some((name, how(name)?))) {
                    found.retain(|own| own.name != name);
                    if above.is_none() {
                        found.push(Field {
                            name,
                            call,
                            how,
                            kind: kind.clone(),
                            class: *own,
                        });
                    }
                } else if names.iter().any(|own| own.ends_with("Field")) {
                    if above.is_none() {
                        let kind = call.callee.last().to_owned();
                        self.column(at, name, call, kind);
                    }
                } else if let Some(all) = managers(code, classes, call, scope) {
                    let model = &mut self.all[at];
                    model.starts.push(name);
                    for own in all {
                        if !model.managers.contains(&own) {
                            model.managers.insert(0, own);
                        }
                    }
                }
            }
        }
        self.all[at].parents = parents;
        found
    }

    fn column(&mut self, at: usize, name: &str, call: &'r Call, kind: String) {
        let named = call.of("db_column").and_then(|ex| match ex {
            Ex::Text(text, _) => Some(text.clone()),
            _ => None,
        });
        let name = named.unwrap_or_else(|| name.to_owned());
        let columns = &mut self.all[at].columns;
        columns.retain(|own| own.name != name);
        columns.push(Column {
            name,
            kind,
            is_first: call.of("primary_key").is_some(),
            to: None,
        });
    }

    fn relate(&mut self, code: &Code<'r>, classes: &Classes, at: usize, field: &Field<'r>) {
        let scope = around(code, field.class);
        let call = field.call;
        let to = match field.kind.as_str() {
            "TaggableManager" => self.tag(code, classes, call, scope),
            _ => {
                let to = call.at(0, "to");
                to.and_then(|ex| self.named(code, ex, scope, Some(at)))
            }
        };
        let Some(to) = to else {
            return;
        };
        let text = |name: &str| call.of(name).and_then(|ex| text_of(code, ex, scope));
        let mut between = None;
        match field.how {
            How::Key | How::One => {
                self.column(at, &format!("{}_id", field.name), call, field.kind.clone());
                if let Some(own) = self.all[at].columns.last_mut() {
                    own.to = Some(to);
                }
            }
            How::Both => {
                let named = call.of("through");
                between = named.and_then(|ex| self.named(code, ex, scope, Some(at)));
                if named.is_none() {
                    let own = text("db_table").map(str::to_owned);
                    let own =
                        own.unwrap_or_else(|| format!("{}_{}", self.all[at].table, field.name));
                    between = Some(self.all.len());
                    let model = self.between(own, at, to, call.line);
                    self.all.push(model);
                }
            }
            How::Generic => {}
        }
        let on_delete = call.of("on_delete").or_else(|| call.args.get(1));
        self.all[at].relations.push(Relation {
            name: field.name,
            how: field.how,
            to,
            between,
            class: field.class,
            line: call.line,
            on_delete: match on_delete {
                Some(Ex::Call(own)) => own.callee.last().to_owned(),
                own => own.map_or("", Ex::last).to_owned(),
            },
            related: text("related_name").map(str::to_owned),
            asked: text("related_query_name").map(str::to_owned),
            is_tags: field.kind == "TaggableManager",
        });
    }

    /// The model of the tags of `TaggableManager(through=Tagged)`.
    fn tag(&self, code: &Code<'r>, classes: &Classes, call: &'r Call, scope: Id) -> Option<usize> {
        let through = self.named(code, call.of("through")?, scope, None)?;
        let class = self.all[through].class?;
        let (bind, own) = classes.field(code, class, "tag")?;
        let to = call_of(bind)?.at(0, "to")?;
        self.named(code, to, around(code, own), Some(through))
    }

    /// The table between two models, with a key to each one.
    fn between(&self, table: String, at: usize, to: usize, line: u32) -> Model<'r> {
        let key = |own: usize, before: &str| Column {
            name: format!("{before}{}_id", self.all[own].name.to_lowercase()),
            kind: "ForeignKey".to_owned(),
            is_first: false,
            to: Some(own),
        };
        let both = if at == to {
            [key(at, "from_"), key(to, "to_")]
        } else {
            [key(at, ""), key(to, "")]
        };
        Model {
            table,
            file: self.all[at].file,
            line,
            name: self.all[at].name.clone(),
            columns: both.into(),
            ..Model::default()
        }
    }

    /// The names of a relation on its other side.
    fn turn(&mut self, at: usize, place: usize) {
        let own = &self.all[at].relations[place];
        if own.how == How::Generic {
            return;
        }
        // The rows of a proxy are the ones of its base.
        let to = self.base(own.to);
        let small = self.all[at].name.to_lowercase();
        let fill = |text: &String| {
            let text = text.replace("%(class)s", &small);
            text.replace("%(app_label)s", &self.all[at].label.to_lowercase())
        };
        let related = own.related.as_ref().map(fill);
        let has_no_name = related.as_ref().is_some_and(|own| own.ends_with('+'));
        let row = related.clone().unwrap_or_else(|| match own.how {
            How::One => small.clone(),
            _ => format!("{small}_set"),
        });
        let asked = own.asked.as_ref().map(fill);
        let asked = asked.or(related).unwrap_or(small);
        let to = &mut self.all[to];
        to.pointed.push((at, place));
        if !has_no_name {
            to.back.insert(row, (at, place));
            to.asked.insert(asked, (at, place));
        }
    }

    /// The table as SQL, for the schema of the repository.
    pub(super) fn sql(&self, at: usize) -> String {
        let model = &self.all[at];
        let first = |at: usize| {
            let mut own = self.all[at].columns.iter().filter(|own| own.is_first);
            own.next().map_or("id", |own| own.name.as_str())
        };
        let to = |at: usize| {
            format!(
                " REFERENCES {}({})",
                written(&self.all[at].table),
                written(first(at))
            )
        };
        let mut parts = Vec::new();
        if let Some(above) = model.parents.first() {
            let name = format!("{}_ptr_id", self.all[*above].name.to_lowercase());
            parts.push(format!("{name} OneToOneField PRIMARY KEY{}", to(*above)));
        } else if !model.columns.iter().any(|own| own.is_first) {
            parts.push("id AutoField PRIMARY KEY".to_owned());
        }
        parts.extend(model.columns.iter().map(|own| {
            let first = if own.is_first { " PRIMARY KEY" } else { "" };
            let to = own.to.map(to).unwrap_or_default();
            format!("{} {}{first}{to}", written(&own.name), own.kind)
        }));
        let table = written(&model.table);
        format!("CREATE TABLE {table} ({});", parts.join(", "))
    }
}
