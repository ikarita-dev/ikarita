//! The expressions of a function that choose, repeat or end (33d).

use syn::Expr;

use super::At;
use super::around::names_of;
use super::body::Body;
use super::text::is_constant;
use crate::source::unraw;

impl Body<'_, '_> {
    /// `T::HAS_TEST`, `Self::HAS_TEST`, and the same with `!`.
    fn is_switch(&self, cond: &Expr) -> bool {
        match cond {
            Expr::Unary(own) => self.is_switch(&own.expr),
            Expr::Path(own) => matches!(names_of(&own.path).as_slice(), [ty, name]
                if is_constant(name) && (ty == "Self" || self.around.bounds.contains_key(ty))),
            _ => false,
        }
    }

    /// The expressions that choose, repeat or end.
    pub(super) fn flow(&mut self, expr: &Expr) -> Option<At> {
        match expr {
            Expr::If(own) => {
                let mark = self.mark();
                self.value(&own.cond);
                let first = self.steps.len();
                let then = self.block(&own.then_branch);
                self.back_to(mark);
                let other = own.else_branch.as_ref().and_then(|own| self.value(&own.1));
                if self.is_switch(&own.cond) {
                    self.switched.push((first, self.steps.len()));
                }
                self.either(then.into_iter().chain(other).collect())
            }
            Expr::Let(own) => {
                let value = self.value(&own.expr);
                self.bind(&own.pat, value);
                None
            }
            Expr::Match(own) => {
                let on = self.value(&own.expr);
                let mut values = Vec::new();
                for arm in &own.arms {
                    let mark = self.mark();
                    self.bind(&arm.pat, on);
                    values.extend(self.value(&arm.body));
                    self.back_to(mark);
                }
                self.either(values)
            }
            Expr::ForLoop(own) => {
                let on = self.value(&own.expr);
                let mark = self.mark();
                self.bind(&own.pat, on);
                self.block(&own.body);
                self.back_to(mark);
                None
            }
            Expr::While(own) => {
                let mark = self.mark();
                self.value(&own.cond);
                self.block(&own.body);
                self.back_to(mark);
                None
            }
            Expr::Loop(own) => {
                self.block(&own.body);
                None
            }
            Expr::Assign(own) => {
                let value = self.value(&own.right);
                match own.left.as_ref() {
                    Expr::Path(path) => {
                        if let Some(name) = path.path.get_ident() {
                            self.assign(&unraw(name), value);
                        }
                    }
                    other => {
                        self.value(other);
                    }
                }
                None
            }
            Expr::Return(own) => {
                let value = own.expr.as_ref().and_then(|own| self.value(own));
                if self.closures == 0 {
                    self.gives.extend(value);
                }
                None
            }
            Expr::Break(own) => {
                own.expr.as_ref().and_then(|own| self.value(own));
                None
            }
            Expr::Range(own) => {
                for end in [&own.start, &own.end].into_iter().flatten() {
                    self.value(end);
                }
                None
            }
            _ => None,
        }
    }
}

/// True for a block, an `if` or a `match` with a `cfg` condition.
pub(super) fn is_chosen(expr: &Expr) -> bool {
    let attributes = match expr {
        Expr::Block(own) => &own.attrs,
        Expr::If(own) => &own.attrs,
        Expr::Match(own) => &own.attrs,
        _ => return false,
    };
    attributes.iter().any(|own| own.path().is_ident("cfg"))
}
