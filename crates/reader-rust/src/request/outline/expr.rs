//! The steps of the expressions of a function (33d, "How a call is
//! followed").

use syn::{Expr, ExprCall, ExprMethodCall, Lit, Macro};

use super::around::names_of;
use super::body::Body;
use super::macros::{calls_of, has_group, is_message};
use super::text::{arguments, has_sql, macro_text, text_of};
use super::{At, MethodCall, Names, Step, Text, TextPart, TypeText};
use crate::patterns::line_of;
use crate::request::words::{
    EXTRACTORS, MAPS, MESSAGE_METHODS, ROUTER, is_holder, is_query_method, is_same_call, verb,
};
use crate::source::unraw;

/// The line where an expression that can be a text starts; 0 for another
/// one.
pub(super) fn first_line(expr: &Expr) -> u32 {
    match expr {
        Expr::Lit(literal) => line_of(literal.lit.span()),
        Expr::Macro(call) => macro_line(&call.mac),
        Expr::Path(path) => {
            let first = path.path.segments.first();
            first.map_or(0, |first| line_of(first.ident.span()))
        }
        Expr::Binary(sum) => first_line(&sum.left),
        Expr::MethodCall(call) => first_line(&call.receiver),
        Expr::Call(call) => first_line(&call.func),
        Expr::Reference(own) => line_of(own.and_token.span),
        Expr::Paren(own) => first_line(&own.expr),
        Expr::Group(own) => first_line(&own.expr),
        _ => 0,
    }
}

fn macro_line(mac: &Macro) -> u32 {
    line_of(mac.bang_token.span)
}

fn first_type(args: &syn::AngleBracketedGenericArguments) -> Option<&syn::Type> {
    args.args.iter().find_map(|arg| match arg {
        syn::GenericArgument::Type(ty) => Some(ty),
        _ => None,
    })
}

/// The type inside a holder that a call makes: `Session` of
/// `Extension::<Session>::from_request_parts(…)`.
fn held_type(path: &syn::Path) -> Option<&syn::Type> {
    let holder = path.segments.iter().rev().nth(1)?;
    match &holder.arguments {
        syn::PathArguments::AngleBracketed(args) if is_holder(&holder.ident.to_string()) => {
            first_type(args)
        }
        _ => None,
    }
}

/// The values of the arguments; no value when none is known.
fn known(values: Vec<Option<At>>) -> Vec<Option<At>> {
    if values.iter().any(Option::is_some) {
        values
    } else {
        Vec::new()
    }
}

/// True for a method router that a function makes: a closure that it gets
/// can be the handler (`pages(metrics, || async { … })`).
fn is_wrapped(expr: &Expr) -> bool {
    match expr {
        Expr::MethodCall(call) => is_wrapped(&call.receiver),
        Expr::Call(_) => true,
        _ => false,
    }
}

impl Body<'_, '_> {
    /// The names of a path in an expression: `Session::load` for
    /// `<Session as Load<T>>::load`.
    fn written(&self, path: &syn::ExprPath) -> Names {
        let names = names_of(&path.path);
        let own = path
            .qself
            .as_ref()
            .map(|own| self.around.type_text(&own.ty));
        match (own, names.last()) {
            (Some(TypeText::Path(own, _)), Some(last)) => {
                own.into_iter().chain([last.clone()]).collect()
            }
            _ => names,
        }
    }

    /// Reads an expression, and gives the step of its value.
    pub(super) fn value(&mut self, expr: &Expr) -> Option<At> {
        match expr {
            Expr::Path(path) => {
                let names = self.written(path);
                if let [name] = names.as_slice()
                    && let Some(value) = self.local(name)
                {
                    return value;
                }
                let names = self.known(names);
                self.path(names)
            }
            Expr::Call(call) => self.call(call),
            Expr::MethodCall(call) => self.method(call),
            Expr::Field(field) => {
                let on = self.value(&field.base)?;
                let name = match &field.member {
                    syn::Member::Named(name) => unraw(name),
                    syn::Member::Unnamed(place) => place.index.to_string(),
                };
                self.step(Step::Field(on, name))
            }
            Expr::Struct(made) => {
                for field in &made.fields {
                    self.value(&field.expr);
                }
                if let Some(rest) = &made.rest {
                    self.value(rest);
                }
                let names = self.names(&made.path);
                self.step(Step::Make(names))
            }
            Expr::Lit(_) => self.sql(expr),
            Expr::Macro(call) => self.macro_call(&call.mac),
            Expr::Binary(two) => {
                let text = self.sql(expr);
                if text.is_none() {
                    self.value(&two.left);
                }
                self.value(&two.right);
                text
            }
            Expr::Reference(own) => self.value(&own.expr),
            Expr::Paren(own) => self.value(&own.expr),
            Expr::Group(own) => self.value(&own.expr),
            Expr::Unary(own) => self.value(&own.expr),
            Expr::Cast(own) => self.value(&own.expr),
            Expr::Try(own) => self.value(&own.expr),
            Expr::Await(own) => self.value(&own.base),
            Expr::Index(own) => {
                self.value(&own.index);
                self.value(&own.expr)
            }
            Expr::Tuple(own) => {
                let values: Vec<_> = own.elems.iter().map(|own| self.value(own)).collect();
                let known = values.iter().any(Option::is_some);
                known.then(|| self.step(Step::Tuple(values)))?
            }
            Expr::Array(own) => {
                let values: Vec<_> = own.elems.iter().map(|own| self.value(own)).collect();
                values.into_iter().flatten().next()
            }
            Expr::Repeat(own) => self.value(&own.expr),
            Expr::Block(own) => self.block(&own.block),
            Expr::Async(own) => self.block(&own.block),
            Expr::Unsafe(own) => self.block(&own.block),
            Expr::Closure(own) => {
                self.closure(own, "", None);
                None
            }
            _ => self.flow(expr),
        }
    }

    /// The step of a text that can be SQL.
    fn sql(&mut self, expr: &Expr) -> Option<At> {
        if self.quiet {
            return None;
        }
        let text = text_of(expr, false).filter(has_sql)?;
        self.step(Step::Text(text, first_line(expr)))
    }

    fn call(&mut self, call: &ExprCall) -> Option<At> {
        let wraps = std::mem::take(&mut self.wraps);
        if let Expr::Path(path) = call.func.as_ref() {
            let names = self.known(self.written(path));
            let last = names.last().map(String::as_str).unwrap_or_default();
            if let (Some(_), Some(Expr::Closure(closure)), 1) =
                (verb(last), call.args.first(), call.args.len())
            {
                let to = self.path(names)?;
                let answer = self.answer(closure);
                let line = first_line(&call.func);
                return self.step(Step::Call(to, vec![answer], line));
            }
            if is_same_call(&names) && call.args.len() == 1 {
                return self.value(call.args.first()?);
            }
        }
        let to = self.value(&call.func);
        let args = call.args.iter().map(|arg| match arg {
            Expr::Closure(closure) if wraps => self.answer(closure),
            other => self.value(other),
        });
        let args = args.collect();
        let args = known(args);
        if let Expr::Path(path) = call.func.as_ref()
            && let Some(held) = held_type(&path.path)
        {
            let held = self.around.type_text(held);
            self.step(Step::Call(to?, args, first_line(&call.func)));
            return self.step(Step::Typed(held));
        }
        self.step(Step::Call(to?, args, first_line(&call.func)))
    }

    fn method(&mut self, call: &ExprMethodCall) -> Option<At> {
        let name = unraw(&call.method);
        // `parts.extract::<Session>()`.
        if let ("extract", Some(ty)) = (name.as_str(), call.turbofish.as_ref().and_then(first_type))
        {
            let ty = self.around.type_text(ty);
            if let TypeText::Path(names, _) = &ty {
                for own in EXTRACTORS {
                    let names = names.iter().cloned().chain([own.to_owned()]);
                    self.path(names.collect());
                }
            }
            return self.step(Step::Typed(ty));
        }
        let line = line_of(call.method.span());
        let on = self.value(&call.receiver);
        let router = ROUTER.contains(&name.as_str());
        let query = is_query_method(&name, call.args.len());
        let mut inner = None;
        let args = if router && call.args.len() == 2 {
            let mut args = call.args.iter();
            let path = args.next()?;
            let text = text_of(path, true).unwrap_or_else(|| vec![TextPart::Hole]);
            let path = self.step(Step::Text(text, first_line(path)));
            let to = args.next()?;
            self.wraps = is_wrapped(to);
            vec![path, self.value(to)]
        } else if let (Some(Expr::Closure(closure)), 1) = (call.args.first(), call.args.len()) {
            if name == "fallback" || (verb(&name).is_some() && name != "any") {
                vec![self.answer(closure)]
            } else {
                inner = self.closure(closure, &name, on);
                Vec::new()
            }
        } else {
            let quiet = self.quiet;
            self.quiet = quiet || MESSAGE_METHODS.contains(&name.as_str());
            let mut args = Vec::new();
            for arg in &call.args {
                args.push(match arg {
                    Expr::Closure(closure) => self.closure(closure, &name, on),
                    other => self.value(other),
                });
            }
            self.quiet = quiet;
            args
        };
        if on.is_none() && !router && !query {
            return inner;
        }
        let args = if query || args.iter().any(Option::is_some) {
            args
        } else {
            Vec::new()
        };
        let line = if router || !args.is_empty() { line } else { 0 };
        let maps = MAPS.contains(&name.as_str());
        let step = self.step(Step::Method(MethodCall {
            on,
            name,
            args,
            line,
        }));
        if maps && inner.is_some() { inner } else { step }
    }

    pub(super) fn macro_call(&mut self, mac: &Macro) -> Option<At> {
        let names = self.names(&mac.path);
        let name = names
            .last()
            .map(String::as_str)
            .unwrap_or_default()
            .to_owned();
        // `info!("start")`: a message with no call in it.
        if is_message(&name) && !has_group(&mac.tokens) {
            return None;
        }
        let args = arguments(mac);
        let first = args.iter().flatten().find_map(|arg| match arg {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Str(text) => Some(text.value()),
                _ => None,
            },
            _ => None,
        });
        if name == "include_str" {
            return self.step(Step::File(first?, false, macro_line(mac)));
        }
        if name.starts_with("query_file") {
            return self.step(Step::File(first?, true, macro_line(mac)));
        }
        let quiet = self.quiet;
        self.quiet = quiet || is_message(&name);
        let sql = |own: &Text| !self.quiet && has_sql(own);
        let text = args.as_deref().and_then(|args| macro_text(mac, args));
        let text = text.filter(sql);
        let text = text.and_then(|text| self.step(Step::Text(text, macro_line(mac))));
        // The parts of a text that is SQL are not a text of their own, but
        // one that the code chooses (`if new { "JOIN loans" } else { "" }`)
        // is not in the text.
        let inside = |arg: &Expr| text.is_some() && text_of(arg, true).is_some();
        let mut values = Vec::new();
        match args {
            Some(args) => {
                for arg in &args {
                    let quiet = self.quiet;
                    self.quiet = quiet || inside(arg);
                    values.push(self.value(arg));
                    self.quiet = quiet;
                }
            }
            None => {
                for names in calls_of(&mac.tokens) {
                    let local = matches!(names.as_slice(), [one] if self.local(one).is_some());
                    if !local {
                        self.path(names);
                    }
                }
            }
        }
        self.quiet = quiet;
        if text.is_some() {
            return text;
        }
        match name.as_str() {
            "vec" => values.into_iter().flatten().next(),
            "join" | "try_join" => self.step(Step::Tuple(values)),
            "format" | "concat" | "write" | "writeln" | "matches" | "json" => None,
            _ if is_message(&name) => None,
            _ => self.step(Step::Macro(names)),
        }
    }
}
