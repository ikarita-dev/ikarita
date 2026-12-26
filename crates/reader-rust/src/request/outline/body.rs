//! The body of one function in the outline (33d, "How a call is
//! followed"): its steps, its variables and the patterns that give a
//! variable its value. The value of an expression is the number of its
//! step.

use std::collections::HashMap;

use syn::{Block, Pat, Stmt};

use super::around::{Around, names_of};
use super::flow::is_chosen;
use super::items::Items;
use super::{At, Function, Names, Step, TypeText};
use crate::patterns::line_of;
use crate::request::words::{ELEMENT, is_same_call};
use crate::source::unraw;

/// One body as it is read.
pub(super) struct Body<'i, 'a> {
    pub items: &'i mut Items,
    pub around: &'a Around,
    pub steps: Vec<Step>,
    /// The variables, the last one first in a search.
    locals: Vec<(String, Option<At>)>,
    /// The step of each path that is not a variable.
    paths: HashMap<Names, At>,
    pub gives: Vec<At>,
    pub switched: Vec<(usize, usize)>,
    /// True inside a text that a person reads: no SQL.
    pub quiet: bool,
    /// True for the next call when it makes the method router of a route.
    pub wraps: bool,
    /// How many closures are around the code.
    pub closures: usize,
}

impl<'i, 'a> Body<'i, 'a> {
    pub(super) fn new(items: &'i mut Items, around: &'a Around) -> Self {
        Body {
            items,
            around,
            steps: Vec::new(),
            locals: Vec::new(),
            paths: HashMap::new(),
            gives: Vec::new(),
            switched: Vec::new(),
            quiet: false,
            wraps: false,
            closures: 0,
        }
    }

    /// The steps, and the ones whose value the function gives.
    pub(super) fn done(self) -> (Vec<Step>, Vec<At>) {
        (self.steps, self.gives)
    }

    /// Adds a step, while the budget of the file lasts.
    pub(super) fn step(&mut self, step: Step) -> Option<At> {
        self.items.left = self.items.left.checked_sub(1)?;
        let at = At::try_from(self.steps.len()).ok()?;
        self.steps.push(step);
        Some(at)
    }

    pub(super) fn parameter_named(&mut self, name: &str, ty: TypeText) {
        let at = self.typed(ty);
        self.locals.push((name.to_owned(), at));
    }

    pub(super) fn parameter(&mut self, pat: &Pat, ty: TypeText) -> Option<At> {
        let at = self.typed(ty);
        self.bind(pat, at);
        at
    }

    fn typed(&mut self, ty: TypeText) -> Option<At> {
        match ty {
            TypeText::Unknown => None,
            known => self.step(Step::Typed(known)),
        }
    }

    /// The code of a complete function.
    pub(super) fn whole(&mut self, block: &Block) {
        let value = self.block(block);
        self.gives.extend(value);
    }

    /// A closure that answers a route: a function of the outline.
    pub(super) fn answer(&mut self, closure: &syn::ExprClosure) -> Option<At> {
        let line = line_of(closure.inputs_begin.span);
        let around = self.around;
        let module = self.items.module.clone();
        let mut body = Body::new(self.items, around);
        let mut parameters = Vec::new();
        for input in &closure.inputs {
            match input {
                Pat::Type(input) => {
                    let ty = around.type_text(&input.ty);
                    parameters.push(body.parameter(&input.pat, ty));
                }
                other => {
                    body.bind(other, None);
                    parameters.push(None);
                }
            }
        }
        let value = body.value(&closure.body);
        body.gives.extend(value);
        let (steps, gives) = body.done();
        let last = match &*closure.body {
            syn::Expr::Block(syn::ExprBlock { block, .. })
            | syn::Expr::Async(syn::ExprAsync { block, .. }) => {
                line_of(block.brace_token.span.close())
            }
            _ => steps.iter().filter_map(Step::line).max().unwrap_or(line),
        };
        let functions = &mut self.items.outline.functions;
        let number = functions.len();
        functions.push(Function {
            module,
            name: format!("closure at line {line}"),
            closure: true,
            parameters,
            steps,
            gives,
            has_body: true,
            lines: Some((line, last)),
            ..Function::default()
        });
        self.step(Step::Closure(number))
    }

    /// The names of a path in the code: `Self` is the type of the `impl`
    /// block, and a type parameter is its trait.
    pub(super) fn names(&self, path: &syn::Path) -> Names {
        self.known(names_of(path))
    }

    /// `names`, for the names of a path.
    pub(super) fn known(&self, names: Names) -> Names {
        let Some((first, rest)) = names.split_first() else {
            return names;
        };
        let own = if first == "Self" {
            self.around.owner.as_ref()
        } else if rest.is_empty() {
            None
        } else {
            self.around.bounds.get(first)
        };
        match own {
            Some(TypeText::Path(own, _)) => own.iter().chain(rest).cloned().collect(),
            _ => names,
        }
    }

    /// The step of a path that is not a variable, one time.
    pub(super) fn path(&mut self, names: Names) -> Option<At> {
        if let Some(at) = self.paths.get(&names) {
            return Some(*at);
        }
        let at = self.step(Step::Path(names.clone()))?;
        self.paths.insert(names, at);
        Some(at)
    }

    /// The value of a variable: `None` when no variable has this name.
    pub(super) fn local(&self, name: &str) -> Option<Option<At>> {
        let mut locals = self.locals.iter().rev();
        locals.find(|(own, _)| own == name).map(|(_, at)| *at)
    }

    /// Gives a variable a new value. The code almost always makes it from
    /// the old one (`app = app.merge(...)`).
    pub(super) fn assign(&mut self, name: &str, value: Option<At>) {
        let mut locals = self.locals.iter_mut().rev();
        if let Some(local) = locals.find(|(own, _)| own == name) {
            local.1 = value.or(local.1);
        }
    }

    pub(super) fn mark(&self) -> usize {
        self.locals.len()
    }

    pub(super) fn back_to(&mut self, mark: usize) {
        self.locals.truncate(mark);
    }

    /// One of the values, or none.
    pub(super) fn either(&mut self, mut values: Vec<At>) -> Option<At> {
        values.dedup();
        match values.as_slice() {
            [] => None,
            [one] => Some(*one),
            _ => self.step(Step::Either(values)),
        }
    }

    pub(super) fn block(&mut self, block: &Block) -> Option<At> {
        let mark = self.mark();
        let mut value = None;
        // `#[cfg(a)] { one() } #[cfg(not(a))] { two() }`: the value of each.
        let mut chosen = Vec::new();
        for statement in &block.stmts {
            value = None;
            match statement {
                Stmt::Local(local) => {
                    let mut at = None;
                    if let Some(init) = &local.init {
                        at = self.value(&init.expr);
                        if let Some((_, other)) = &init.diverge {
                            self.value(other);
                        }
                    }
                    self.bind(&local.pat, at);
                }
                Stmt::Item(item) => self.items.item(item),
                Stmt::Expr(expr, end) => {
                    let at = self.value(expr);
                    let is_choice = is_chosen(expr);
                    if end.is_none() && is_choice {
                        chosen.extend(at);
                    } else if end.is_none() {
                        value = at;
                    }
                }
                Stmt::Macro(call) => {
                    let at = self.macro_call(&call.mac);
                    if call.semi_token.is_none() {
                        value = at;
                    }
                }
            }
        }
        self.back_to(mark);
        chosen.extend(value);
        self.either(chosen)
    }

    /// Gives the variables of a pattern their values.
    pub(super) fn bind(&mut self, pat: &Pat, value: Option<At>) {
        match pat {
            Pat::Ident(name) => {
                self.locals.push((unraw(&name.ident), value));
                if let Some((_, inner)) = &name.subpat {
                    self.bind(inner, value);
                }
            }
            Pat::Type(pat) => {
                let typed = self.around.type_text(&pat.ty);
                let typed = self.typed(typed);
                let both = self.either(typed.into_iter().chain(value).collect());
                self.bind(&pat.pat, both);
            }
            Pat::Tuple(tuple) => self.bind_places("", tuple.elems.iter(), value),
            Pat::TupleStruct(pat) => {
                let names = names_of(&pat.path);
                if is_same_call(&names) {
                    if let Some(inner) = pat.elems.first() {
                        self.bind(inner, value);
                    }
                } else {
                    let value = value.filter(|_| names.last().is_none_or(|last| last != "Err"));
                    self.bind_places(&of_variant(&names), pat.elems.iter(), value);
                }
            }
            Pat::Struct(pat) => {
                let variant = of_variant(&names_of(&pat.path));
                for field in &pat.fields {
                    let name = match &field.member {
                        syn::Member::Named(name) => unraw(name),
                        syn::Member::Unnamed(place) => place.index.to_string(),
                    };
                    let at = value.and_then(|value| {
                        self.step(Step::Field(value, format!("{variant}{name}")))
                    });
                    self.bind(&field.pat, at);
                }
            }
            Pat::Reference(pat) => self.bind(&pat.pat, value),
            Pat::Paren(pat) => self.bind(&pat.pat, value),
            Pat::Guard(pat) => {
                self.bind(&pat.pat, value);
                self.value(&pat.guard);
            }
            Pat::Slice(pat) => {
                for inner in &pat.elems {
                    self.bind(inner, value);
                }
            }
            Pat::Or(pat) => {
                for case in &pat.cases {
                    self.bind(case, value);
                }
            }
            _ => {}
        }
    }

    fn bind_places<'p>(
        &mut self,
        variant: &str,
        places: impl Iterator<Item = &'p Pat>,
        value: Option<At>,
    ) {
        // After `..` the number of a place is not known.
        let mut known = value;
        for (number, inner) in places.enumerate() {
            if matches!(inner, Pat::Rest(_)) {
                known = None;
                continue;
            }
            let at = known.and_then(|at| self.step(Step::Field(at, format!("{variant}{number}"))));
            self.bind(inner, at);
        }
    }

    /// A closure that a method gets: its first variable is the value of
    /// the method, for the methods of `ELEMENT`.
    pub(super) fn closure(
        &mut self,
        closure: &syn::ExprClosure,
        method: &str,
        on: Option<At>,
    ) -> Option<At> {
        let mark = self.mark();
        let on = on.filter(|_| ELEMENT.contains(&method));
        for (number, input) in closure.inputs.iter().enumerate() {
            self.bind(input, on.filter(|_| number == 0));
        }
        self.closures += 1;
        let value = self.value(&closure.body);
        self.closures -= 1;
        self.back_to(mark);
        value
    }
}

/// `Paid.` for a pattern of `Status::Paid`: the fields of an enum have the
/// name of their variant in front.
fn of_variant(names: &Names) -> String {
    match names.as_slice() {
        [.., _, variant] => format!("{variant}."),
        _ => String::new(),
    }
}
