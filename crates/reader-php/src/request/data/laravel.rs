//! The calls of Laravel that read and write a table (35a).

use ikarita_model::{Place, Stop, TableAccess, TableFact};

use super::names::{between, plural};
use super::{Call, Data, Here, Of, Own, Tables};
use crate::parse::Ask;
use crate::request::RouteTo;

mod calls;

use calls::{LINKS, NAMES, OF_LIST, OF_ROW, READS, RELATIONS, ROWS, SAME, SQL, WRITES};

pub(super) const REQUEST: &str = "Illuminate\\Http\\Request";
/// What the model of a person who signs in extends or is.
pub(super) const AUTH: [&str; 2] = [
    "Illuminate\\Foundation\\Auth\\User",
    "Illuminate\\Contracts\\Auth\\Authenticatable",
];

impl Tables<'_> {
    pub(super) fn laravel_call(&self, of: Of, call: Call<'_>, here: &mut Here<'_>) -> Option<Of> {
        let method = call.method;
        let reads = READS.contains(&method);
        let writes = WRITES.contains(&method);
        match of {
            Of::Object(class) => self.of_object(&class, call, here),
            Of::Named(table) => {
                if writes {
                    here.table(&table, TableAccess::Write, call.line);
                }
                if reads {
                    here.reads(&table, call.line);
                }
                (!reads && !writes).then_some(Of::Named(table))
            }
            Of::Open => {
                let names = NAMES.contains(&method) && method != "has";
                if reads || writes || names || LINKS.contains(&method) {
                    here.open(call.line);
                }
                Some(Of::Open)
            }
            Of::Between(data, table) => {
                if LINKS.contains(&method) {
                    here.table(&table, TableAccess::Write, call.line);
                    return None;
                }
                if reads {
                    here.reads(&table, call.line);
                }
                match self.of_rows(&data, call, (true, false), here) {
                    Some(Of::Query(data)) => Some(Of::Between(data, table)),
                    of => of,
                }
            }
            Of::Query(data) => self.of_rows(&data, call, (true, false), here),
            Of::Model(data) => self.of_rows(&data, call, (true, true), here),
            Of::Row(data) => self.of_rows(&data, call, (false, false), here),
            Of::Table(_) | Of::Locator => None,
        }
    }

    fn of_object(&self, class: &str, call: Call<'_>, here: &mut Here<'_>) -> Option<Of> {
        let own = self.class(class);
        let own = if class == here.this.name {
            Some(here.this)
        } else {
            own.as_deref()
        };
        if let Some(own) = own.filter(|own| own.method(call.method).is_some()) {
            return self.run(own, call, here);
        }
        if let Some(own) = own.filter(|own| own.model && RELATIONS.contains(&call.method)) {
            return self.declared(own, call);
        }
        let facade = class.strip_prefix("Illuminate\\Support\\Facades\\");
        match (call.method, call.words.first()) {
            ("user", None) if class.ends_with("Request") || facade == Some("Auth") => {
                self.object(self.user.as_deref()?)
            }
            ("table", word) if facade == Some("DB") || class == "DB" => {
                let word = word.filter(|word| !word.is_empty());
                if word.is_none() {
                    here.open(call.line);
                }
                word.map(|word| Of::Named(name(word).to_owned()))
            }
            // The text of SQL names its tables; the reader does not read it.
            (method, None) if (facade == Some("DB") || class == "DB") && SQL.contains(&method) => {
                here.open(call.line);
                None
            }
            // `app()->make(X::class)`.
            ("make", Some(word)) if word.contains('\\') => self.object(word),
            _ => None,
        }
    }

    /// A call of a query, of a model or of one of its rows.
    fn of_rows(
        &self,
        data: &Data,
        call: Call<'_>,
        (query, model): (bool, bool),
        here: &mut Here<'_>,
    ) -> Option<Of> {
        let method = call.method;
        let same = |data: &Data| {
            if query {
                Of::Query(data.clone())
            } else {
                Of::Row(data.clone())
            }
        };
        let own = data.class.as_deref().and_then(|class| self.class(class));
        let own = own.as_deref();
        if let Some(own) = own {
            if RELATIONS.contains(&method) && !query {
                return self.declared(own, call);
            }
            if own.method(method).is_some() {
                let result = self.run(own, call, here);
                return result.or_else(|| query.then(|| same(data)));
            }
            let scopes: Vec<String> = match method {
                "scopes" => call
                    .words
                    .iter()
                    .map(|word| word.to_ascii_lowercase())
                    .collect(),
                method => vec![method.to_owned()],
            };
            let scopes = scopes.iter().map(|name| format!("scope{name}"));
            let scopes: Vec<String> = { scopes }
                .filter(|name| own.method(name).is_some())
                .collect();
            for name in &scopes {
                here.step(own, name);
            }
            if !scopes.is_empty() {
                return Some(Of::Query(data.clone()));
            }
            // A list has `has` too.
            if NAMES.contains(&method) && (query || model || method != "has") {
                self.related(own, call, here);
            }
        }
        if method == "getconnection" {
            return Some(Of::Object("DB".to_owned()));
        }
        if WRITES.contains(&method) && (query || !OF_LIST.contains(&method)) {
            here.write(data, call.line);
        }
        if READS.contains(&method)
            && (query || OF_ROW.contains(&method))
            && !method.starts_with("load")
        {
            here.read(data, call.line);
        }
        if LINKS.contains(&method) {
            here.open(call.line);
        }
        if ROWS.contains(&method) {
            return Some(Of::Row(data.clone()));
        }
        if READS.contains(&method) || WRITES.contains(&method) {
            return SAME.contains(&method).then(|| same(data));
        }
        if query || model {
            return Some(Of::Query(data.clone()));
        }
        if method == "gettable" {
            return Some(Of::Row(data.clone()));
        }
        // `$order->newQuery()` and `$orders->where(…)`.
        if matches!(method, "newquery" | "query") {
            return Some(Of::Query(data.clone()));
        }
        SAME.contains(&method).then(|| same(data))
    }

    /// The rows that Laravel finds itself for the parameters of a route:
    /// `/orders/{order}` with `Order $order`.
    pub(crate) fn bound<'r>(&self, routes: impl Iterator<Item = &'r RouteTo>) -> Vec<TableFact> {
        let mut found = Vec::new();
        for route in routes.filter(|_| !self.cake) {
            let Some((to, member)) = route
                .to
                .as_ref()
                .and_then(|to| Some((to, to.member.as_ref()?)))
            else {
                continue;
            };
            let file = self.context.files.code(&to.path).into_iter();
            let mut members = file.flat_map(|file| &file.inside.members);
            let name = member.to_ascii_lowercase();
            let Some(member) = members.find(|member| member.name == name) else {
                continue;
            };
            for (name, class, line) in &member.takes {
                let mut words = route.start.label.split(['{', '}']).skip(1).step_by(2);
                let own = |word: &str| {
                    let word = word.split([':', '?']).next().unwrap_or_default();
                    word.replace('_', "")
                        .eq_ignore_ascii_case(&name.replace('_', ""))
                };
                let data = self.class(class).filter(|_| words.any(own));
                if let Some(data) = data.and_then(|class| self.data(&class)) {
                    found.push(TableFact {
                        from: Stop::member(&to.path, &member.name),
                        table: data.table,
                        access: TableAccess::Read,
                        sure: true,
                        place: Place::line(&to.path, *line),
                    });
                }
            }
        }
        found
    }

    /// The query of a method that declares a relation.
    pub(super) fn relation(&self, own: &Own<'_>, name: &str, depth: usize) -> Option<Of> {
        let (_, member) = own.method(name)?;
        let declares = |ask: &Ask| matches!(ask, Ask::Call(_, method, ..) if RELATIONS.contains(&method.as_str()));
        member
            .asks
            .iter()
            .any(declares)
            .then(|| self.given(own, name, depth))?
    }

    /// `$this->hasMany(Line::class)`.
    fn declared(&self, own: &Own<'_>, call: Call<'_>) -> Option<Of> {
        let other = self.class(call.words.first()?)?;
        let data = self.data(&other)?;
        // The table between two: its name or its class, and never a key.
        let table = |at: usize| {
            let word = call.words.get(at)?;
            let word = word.strip_prefix("table.").unwrap_or(word);
            if word.contains('\\') {
                let class = self.class(word)?;
                return Some(self.data(&class)?.table);
            }
            (!word.ends_with("_id")).then(|| word.to_owned())
        };
        Some(match call.method {
            "belongstomany" => {
                let table = table(1);
                Of::Between(
                    data,
                    table.unwrap_or_else(|| between(&own.name, &other.name)),
                )
            }
            "hasmanythrough" | "hasonethrough" => {
                let through = self.class(call.words.get(1)?)?;
                Of::Between(data, self.data(&through)?.table)
            }
            // `morphToMany(Tag::class, 'taggable')` has the table `taggables`.
            "morphtomany" | "morphedbymany" => {
                let table = table(2).or_else(|| Some(plural(call.words.get(1)?)));
                Of::Between(data, table?)
            }
            _ => Of::Query(data),
        })
    }
}

/// `orders` of `orders as o`.
fn name(word: &str) -> &str {
    word.split([' ', ',']).next().unwrap_or(word)
}
