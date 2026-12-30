//! The decorators of a view that ask who the user is: `@login_required`.

use ikarita_model::TableAccess::Read;

use super::Reader;
use crate::request::code::{Id, Value};
use crate::request::outline::{Ex, Function};

const SIGNED_IN: [&str; 4] = [
    "login_required",
    "permission_required",
    "staff_member_required",
    "user_passes_test",
];

impl<'r> Reader<'_, 'r> {
    pub(super) fn signed_in(&mut self, function: &'r Function) {
        let around = Id {
            file: self.scope.file,
            at: function.around,
        };
        for ex in &function.decorators {
            let name = match ex {
                Ex::Call(call) => &call.callee,
                ex => ex,
            };
            if let Some(Value::Lib(full)) = self.kinds.code.value(name, around, 0)
                && full.starts_with("django.contrib.")
                && SIGNED_IN.iter().any(|own| full.ends_with(own))
            {
                self.add(self.kinds.models.user, Read, function.line);
            }
            if matches!(self.kinds.code.value(name, around, 0),
                Some(Value::Lib(full)) if full == "rest_framework.decorators.api_view")
            {
                self.api_view(function.line);
            }
        }
    }
}
