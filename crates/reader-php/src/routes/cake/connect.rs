use ikarita_model::Place;

use super::Cake;
use super::limits::Limits;
use super::scope::{Class, Goal, Scope};
use super::template::{Spot, Template};
use crate::parse::HOLE;

/// One route as the code connects it: its keys have no value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Connected {
    pub template: Template,
    pub goal: Goal,
    pub methods: Vec<String>,
    pub class: Class,
    pub limits: Limits,
    pub spot: Spot,
}

impl Connected {
    pub(super) fn action(&self) -> String {
        let action = self.goal.action.as_deref();
        action.map_or("index".to_owned(), |name| self.class.method_name(name))
    }

    /// True when this route takes each request that both can answer, as far
    /// as the methods and the branches of the code say it.
    pub(super) fn always_before(&self, other: &Connected) -> bool {
        let any = |method: &String| method == "ANY";
        let each = |method: &String| self.methods.contains(method);
        (self.methods.iter().any(any) || other.methods.iter().all(each))
            && !self.methods.iter().any(|method| method.contains(HOLE))
            && self.spot.runs_with(&other.spot)
    }
}

/// What a call of the route builder gives besides its path and its target.
pub(super) struct Call<'s> {
    pub place: &'s Place,
    pub scope: &'s Scope,
    pub limits: Limits,
    /// The route class of the route itself.
    pub class: Option<Class>,
}

impl Cake<'_> {
    /// Keeps one route for `finish`.
    pub(super) fn connect(&mut self, path: &str, goal: Goal, methods: Vec<String>, call: Call<'_>) {
        let path = call.scope.join(path);
        // `scope('admin', …)` at the root: CakePHP compares `admin/x` with
        // `/admin/x`, so no request ever gets to it.
        if !path.starts_with('/')
            || !self.out.budget.bytes(path.len())
            || !self.out.budget.steps(self.branches.len() / 64)
        {
            return;
        }
        let line = call.place.line.unwrap_or_default();
        let around = |(first, last): &&(u32, u32)| (*first..=*last).contains(&line);
        self.list.push(Connected {
            template: Template::new(&path, self.colons),
            goal,
            methods,
            class: call.class.unwrap_or(call.scope.class),
            limits: call.limits,
            spot: Spot {
                place: call.place.clone(),
                main: self.main,
                branches: self.branches.iter().filter(around).copied().collect(),
                maybe: self.maybe,
            },
        });
    }
}
