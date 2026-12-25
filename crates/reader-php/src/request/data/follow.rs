//! The values of one method, in the order of its code, and the result of a method that it calls (35a).

use super::here::Here;
use super::{Call, DEPTH, Of, Own, Tables, laravel, names};
use crate::parse::{Ask, Member, is_builder};

impl Tables<'_> {
    /// The values of a method, in their order.
    pub(super) fn follow(&self, member: &Member, here: &mut Here<'_>) -> Vec<Option<Of>> {
        let mut values: Vec<Option<Of>> = Vec::with_capacity(member.asks.len());
        for ask in &member.asks {
            let of = |at: &u32| values.get(*at as usize).cloned().flatten();
            let value = match ask {
                Ask::This => Some(self.this(here.this)),
                Ask::Object(class) => match self.object(class) {
                    Some(Of::Open) => Some(self.asked_of(here)),
                    of => of,
                },
                Ask::Scope(class) => self.scope(class, here.this),
                Ask::Property(at, name, line) => {
                    of(at).and_then(|of| self.property(&of, name, *line, here))
                }
                Ask::Call(at, method, words, line, given) => of(at).and_then(|value| {
                    let given = given.as_ref().and_then(of);
                    let of = value;
                    let call = Call {
                        method,
                        words,
                        line: *line,
                        given: given.as_ref(),
                    };
                    self.call(of, call, here)
                }),
                Ask::Function(names, words, _) => self.function(names, words, here),
                Ask::Row(at) => of(at).and_then(|of| match of {
                    Of::Query(data) | Of::Between(data, _) | Of::Model(data) | Of::Row(data) => {
                        Some(Of::Row(data))
                    }
                    _ => None,
                }),
                Ask::Query(at) => of(at).map(|of| match of {
                    Of::Row(data) | Of::Between(data, _) | Of::Model(data) => Of::Query(data),
                    of => of,
                }),
                Ask::Join(join) => {
                    let query = join.of.as_ref().and_then(of);
                    let value = join.value.as_ref().and_then(of);
                    self.join(query.as_ref(), join, value, here);
                    None
                }
                Ask::Related(at, name) => {
                    let own = of(at);
                    Some(
                        own.and_then(|own| self.by_name(&own, name, here))
                            .unwrap_or(Of::Open),
                    )
                }
            };
            values.push(value);
        }
        values
    }

    /// The query that a method takes: `findOpen` of a table and
    /// `scopeOpen` of a model take a query of their own table.
    fn asked_of(&self, here: &Here<'_>) -> Of {
        let start = if self.cake { "find" } else { "scope" };
        let own = here.member.starts_with(start).then(|| self.data(here.this));
        own.flatten().map_or(Of::Open, Of::Query)
    }

    fn this(&self, own: &Own<'_>) -> Of {
        match self.data(own) {
            Some(data) if self.cake => Of::Table(data),
            Some(data) => Of::Row(data),
            None => Of::Object(own.name.clone()),
        }
    }

    pub(super) fn object(&self, class: &str) -> Option<Of> {
        if is_builder(class) || class.starts_with("Cake\\ORM\\Query") {
            return Some(Of::Open);
        }
        let own = self.class(class);
        Some(own.map_or_else(|| Of::Object(class.to_owned()), |own| self.this(&own)))
    }

    fn scope(&self, class: &str, this: &Own<'_>) -> Option<Of> {
        let of = match class {
            "" => self.this(this),
            "Cake\\ORM\\TableRegistry" => return Some(Of::Locator),
            class => self.object(class)?,
        };
        Some(match of {
            Of::Row(data) => Of::Model(data),
            of => of,
        })
    }

    /// The result of a method that the class has.
    pub(super) fn given(&self, own: &Own<'_>, method: &str, depth: usize) -> Option<Of> {
        let (path, member) = own.method(method)?;
        self.once((own.name.clone(), method.to_owned()), || {
            self.gives(own, (path, member), depth)
        })
    }

    /// A result that the reader looks for one time.
    pub(super) fn once(
        &self,
        key: (String, String),
        find: impl FnOnce() -> Option<Of>,
    ) -> Option<Of> {
        if let Some(known) = self.given.borrow().get(&key) {
            return known.clone();
        }
        let depth = self.open.borrow().len();
        let same = self.open.borrow().get(&key).copied();
        if let Some(above) = same {
            self.cut.set(self.cut.get().min(above));
            return None;
        }
        self.open.borrow_mut().insert(key.clone(), depth);
        let before = self.cut.replace(usize::MAX);
        let found = find();
        self.open.borrow_mut().remove(&key);
        // A result that needed one that is not ready yet is not the last word.
        let cut = Some(self.cut.get()).filter(|above| *above < depth);
        self.cut.set(before.min(cut.unwrap_or(usize::MAX)));
        if found.is_some() || cut.is_none() {
            self.given.borrow_mut().insert(key, found.clone());
        }
        found
    }

    fn gives(&self, own: &Own<'_>, of: (&str, &Member), depth: usize) -> Option<Of> {
        let (path, member) = of;
        let method = member.name.as_str();
        let file = &own.line.iter().find(|(own, _)| own == path)?.1;
        let mut typed = file.inside.returns.iter();
        let typed = typed.find(|(name, _)| name == method);
        let typed = typed.map(|(_, class)| class.as_str());
        let result = match typed {
            Some(class) if matches!(names::short(class), "static" | "self") => Some(self.this(own)),
            Some(class) if !is_list(class) => self.object(class),
            _ => None,
        };
        match result {
            None | Some(Of::Open) if depth < DEPTH => {
                let mut here = Here {
                    path,
                    member: method,
                    this: own,
                    out: None,
                    depth: depth + 1,
                    sure: true,
                };
                let values = self.follow(member, &mut here);
                let mut gives = member.gives.iter();
                gives
                    .find_map(|at| values.get(*at as usize).cloned().flatten())
                    .or(result)
            }
            result => result,
        }
    }

    /// The step to a method of a class, and its result.
    pub(super) fn run(&self, own: &Own<'_>, call: Call<'_>, here: &mut Here<'_>) -> Option<Of> {
        here.step(own, call.method);
        match self.given(own, call.method, here.depth) {
            // `return $this->visible($query)`: a query that goes in and out.
            Some(Of::Open) => call
                .given
                .filter(|of| of.is_query())
                .cloned()
                .or(Some(Of::Open)),
            result => result,
        }
    }

    fn call(&self, of: Of, call: Call<'_>, here: &mut Here<'_>) -> Option<Of> {
        if self.cake {
            self.cake_call(of, call, here)
        } else {
            self.laravel_call(of, call, here)
        }
    }

    fn function(&self, names: &[String], words: &[String], here: &mut Here<'_>) -> Option<Of> {
        let path = self.context.classes.function(self.at, names);
        if let Some(path) = path {
            let file = self.context.files.code(&path)?;
            let own = self.of_file(&path, file);
            let name = names.iter().map(|name| format!("{name}()"));
            let name = { name }.find(|name| own.method(name).is_some())?;
            let call = Call {
                method: &name,
                words,
                line: 0,
                given: None,
            };
            return self.run(&own, call, here);
        }
        match (names.last()?.as_str(), words) {
            ("app" | "resolve", [class]) => self.object(class),
            ("request" | "auth", []) if !self.cake => Some(Of::Object(laravel::REQUEST.to_owned())),
            _ => None,
        }
    }
}

/// A list of rows: only the code says of which table.
fn is_list(class: &str) -> bool {
    names::short(class).ends_with("Collection") || class.ends_with("\\ResultSetInterface")
}
