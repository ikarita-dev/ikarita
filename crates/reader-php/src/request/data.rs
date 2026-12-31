//! The tables that each method of a CakePHP app and of a Laravel app can read or write, and the methods of the objects that it calls (35a): the types come from the text of the code only.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use ikarita_model::TableFact;

use super::layouts::{HOOKS, bases};
use super::steps::{Context, Steps};
use crate::apps::Source;
use crate::parse::{Ask, Member, PhpFile};

mod cake;
mod follow;
mod here;
mod joins;
mod laravel;
mod lookup;
mod models;
mod names;

pub(crate) use here::Found;
use here::Here;

/// The most methods inside each other whose result the reader follows.
const DEPTH: usize = 24;

/// One table: the class of its rows or of itself, and its name.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Data {
    class: Option<String>,
    table: String,
}

/// What a value of the code is.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Of {
    Object(String),
    /// The class of a model itself: `Order::all()`.
    Model(Data),
    /// A table object of CakePHP.
    Table(Data),
    Query(Data),
    Row(Data),
    /// A relation of Laravel with a table between the two.
    Between(Data, String),
    /// `DB::table('orders')`.
    Named(String),
    /// What gives the tables of CakePHP by their names.
    Locator,
    /// A query whose table the code does not name here.
    Open,
}

impl Of {
    fn is_query(&self) -> bool {
        matches!(self, Of::Query(_) | Of::Between(..))
    }
}

/// One class with the files that hold its methods, its own file first.
struct Own<'c> {
    name: String,
    line: Vec<(String, &'c PhpFile)>,
    model: bool,
}

impl<'c> Own<'c> {
    fn path(&self) -> &str {
        &self.line[0].0
    }

    fn method(&self, name: &str) -> Option<(&str, &'c Member)> {
        self.line.iter().find_map(|(path, file)| {
            let mut members = file.inside.members.iter();
            let member = members.find(|member| member.name == name)?;
            Some((path.as_str(), member))
        })
    }
}

/// One call of a value.
#[derive(Clone, Copy)]
struct Call<'a> {
    method: &'a str,
    words: &'a [String],
    line: u32,
    /// Its first argument.
    given: Option<&'a Of>,
}

type Needs<'c> = HashMap<String, Rc<BTreeSet<&'c str>>>;
type Known<'c> = HashMap<String, Option<Rc<Own<'c>>>>;

/// The data of one App.
pub(super) struct Tables<'c> {
    context: &'c Context<'c>,
    at: usize,
    cake: bool,
    known: RefCell<Known<'c>>,
    /// The results of the methods, by class and method.
    given: RefCell<HashMap<(String, String), Option<Of>>>,
    /// The results that the reader looks for now, with their depth, and the
    /// least depth of the ones that a result below them needed.
    open: RefCell<HashMap<(String, String), usize>>,
    cut: Cell<usize>,
    names: RefCell<HashMap<String, String>>,
    needs: RefCell<Needs<'c>>,
    /// The one model of Laravel that can sign in.
    user: Option<String>,
    /// The files of the classes below each base class, and the traits.
    below: BTreeMap<String, Vec<String>>,
    mixins: BTreeSet<String>,
    /// The parents of table classes that have no table (33f).
    parents: BTreeSet<String>,
}

impl<'c> Tables<'c> {
    pub(super) fn new(context: &'c Context<'c>, at: usize) -> Self {
        let mut tables = Tables {
            context,
            at,
            cake: context.run.apps.list[at].source == Source::Cake,
            known: RefCell::default(),
            given: RefCell::default(),
            open: RefCell::default(),
            cut: Cell::new(usize::MAX),
            names: RefCell::default(),
            needs: RefCell::default(),
            user: None,
            below: BTreeMap::new(),
            mixins: BTreeSet::new(),
            parents: BTreeSet::new(),
        };
        tables.user = tables.signs_in();
        for path in &context.kept[at] {
            for base in bases(context.files, context.classes, at, path) {
                let below = tables.below.entry(base).or_default();
                below.push((*path).to_owned());
            }
            let traits = context.files.code(path).into_iter();
            let traits = traits.flat_map(|file| &file.inside.traits);
            let traits = traits.filter_map(|name| context.classes.file(at, name));
            tables.mixins.extend(traits);
        }
        tables.parents = tables.with_no_table();
        tables
    }

    /// The facts of each method of the App.
    pub(super) fn all(&self, steps: Steps) -> (Found, Steps) {
        let mut out = (Found::default(), steps);
        let mut all = Vec::new();
        for path in &self.context.kept[self.at] {
            let Some(file) = self.context.files.code(path) else {
                continue;
            };
            let class = file.decls.first().map(|decl| decl.name.as_str());
            let own = class.and_then(|class| self.class(class));
            // A class with this name can be in another file.
            let own = own
                .filter(|own| own.path() == *path)
                .unwrap_or_else(|| Rc::new(self.of_file(path, file)));
            let is_trait = self.mixins.contains(*path);
            let users = self.below.get(*path);
            let users = users.filter(|_| own.model && !is_trait && !self.has_table(&own));
            match users {
                Some(users) => self.shared(&own, &self.classes(users), &mut out),
                None => self.one(&own, false, &mut out),
            }
            all.extend((!is_trait).then_some(own));
        }
        for own in all.iter().filter(|own| own.line.len() > 1) {
            self.one(own, true, &mut out);
        }
        self.of_models(&all, &mut out.0);
        out
    }

    /// What the methods of a class do; or, for `inherited`, what the ones
    /// that it takes from a trait or from a base class do only here: they
    /// can use the table and the objects of this class.
    fn one(&self, this: &Own<'c>, inherited: bool, out: &mut (Found, Steps)) {
        let mut known = BTreeSet::new();
        let has_table = inherited && self.data(this).is_some();
        for (at, (path, file)) in this.line.iter().enumerate() {
            let below = if inherited && at > 0 && !has_table {
                self.needs_below(path, file)
            } else {
                Rc::default()
            };
            for member in &file.inside.members {
                let is_new = known.insert(member.name.as_str());
                let runs = if inherited {
                    let hook = member.name.is_empty() || HOOKS.contains(&member.name.as_str());
                    let needs = if has_table {
                        member.asks.iter().any(is_this)
                    } else {
                        below.contains(member.name.as_str())
                    };
                    let needs = needs || (self.cake && member.asks.iter().any(joins));
                    at > 0 && !hook && needs
                } else {
                    at == 0
                };
                if is_new && runs {
                    let mut here = Here {
                        path,
                        member: &member.name,
                        this,
                        out: Some(out),
                        depth: 0,
                        sure: true,
                    };
                    self.follow(member, &mut here);
                }
            }
        }
    }

    /// The methods of a trait or of a base class that need the class below
    /// it: they use a property or a method that is not in their file.
    fn needs_below(&self, path: &str, file: &'c PhpFile) -> Rc<BTreeSet<&'c str>> {
        if let Some(known) = self.needs.borrow().get(path) {
            return Rc::clone(known);
        }
        let members = &file.inside.members;
        let own: BTreeSet<&str> = members.iter().map(|own| own.name.as_str()).collect();
        let mut needs: BTreeSet<&str> = BTreeSet::new();
        loop {
            let before = needs.len();
            for member in members {
                let of_this = |at: &u32| member.asks.get(*at as usize).is_some_and(is_this);
                let asks = member.asks.iter().any(|ask| match ask {
                    Ask::Property(at, ..) => of_this(at),
                    Ask::Call(at, name, ..) => {
                        let name = name.as_str();
                        of_this(at) && (!own.contains(name) || needs.contains(name))
                    }
                    _ => false,
                });
                if asks {
                    needs.insert(&member.name);
                }
            }
            if needs.len() == before {
                break;
            }
        }
        let needs = Rc::new(needs);
        self.needs
            .borrow_mut()
            .insert(path.to_owned(), Rc::clone(&needs));
        needs
    }

    /// The methods of a base class with no table: what they do is sure only
    /// when they do it in each class below it.
    fn shared(&self, base: &Own<'c>, users: &[Own<'c>], out: &mut (Found, Steps)) {
        let mut each = Vec::new();
        for user in users.iter().take(MOST) {
            let mut own = (Found::default(), Steps::default());
            // The code of the base class, for the class below it.
            let this = Own {
                name: user.name.clone(),
                line: base.line.clone(),
                model: true,
            };
            self.one(&this, false, &mut own);
            each.push(own);
        }
        let all = users.len() <= MOST;
        for (found, steps) in &each {
            for fact in &found.uses {
                let sure = all && each.iter().all(|(found, _)| found.uses.contains(fact));
                out.0.uses.insert(TableFact {
                    sure,
                    ..fact.clone()
                });
            }
            for step in &steps.0 {
                let sure = all && each.iter().all(|(_, steps)| steps.0.contains(step));
                out.1.add(step.from.clone(), step.to.clone(), sure);
            }
            out.0.open.extend(found.open.iter().cloned());
        }
    }

    fn classes(&self, paths: &[String]) -> Vec<Own<'c>> {
        let files = paths.iter().filter_map(|path| {
            let file = self.context.files.code(path)?;
            Some(self.of_file(path, file))
        });
        files.take(MOST + 1).collect()
    }
}

/// The most classes that a shared method counts for.
const MOST: usize = 4;

/// True for the object itself, and for its class.
fn is_this(ask: &Ask) -> bool {
    matches!(ask, Ask::This) || matches!(ask, Ask::Scope(class) if class.is_empty())
}

/// True for a call that names the associations of the class.
fn joins(ask: &Ask) -> bool {
    matches!(ask, Ask::Call(_, name, ..) if cake::JOINS.contains(&name.as_str()))
}

#[cfg(test)]
mod tests;
