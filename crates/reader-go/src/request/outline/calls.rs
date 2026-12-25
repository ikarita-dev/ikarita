//! The calls of a function body.

use tree_sitter::Node;

use super::body::Body;
use super::{At, Call, Step};
use crate::patterns::{call_name, items, line, text};

/// The packages whose texts a person reads: a log or an error.
const MESSAGES: [&str; 7] = ["log", "slog", "errors", "logger", "logrus", "zap", "klog"];

/// The methods whose texts a person reads.
const MESSAGE_METHODS: [&str; 22] = [
    "Error", "Errorf", "Errorw", "Warn", "Warnf", "Warnw", "Warning", "Info", "Infof", "Infow",
    "Debug", "Debugf", "Debugw", "Fatal", "Fatalf", "Panic", "Panicf", "Print", "Printf",
    "Println", "Log", "Logf",
];

impl Body<'_> {
    pub(super) fn call(&mut self, node: Node<'_>, depth: usize) -> Option<At> {
        let function = node.child_by_field_name("function")?;
        let message = self.is_message(node);
        let callee = self.expr(function, depth + 1);
        let list = node.child_by_field_name("arguments")?;
        let own = items(list);
        let place = own.first().map_or_else(|| line(list), |first| line(*first));
        let mut args = Vec::with_capacity(own.len());
        for arg in own {
            let is_text = arg.kind().ends_with("_string_literal");
            args.push(if message && is_text {
                None
            } else {
                self.expr(arg, depth + 1)
            });
        }
        while args.last().is_some_and(Option::is_none) {
            args.pop();
        }
        // `new(T)` and `make(map[string]T)` give a value of the type.
        if matches!(text(function, self.source), "new" | "make") {
            return args.into_iter().flatten().next();
        }
        // `[]byte(x)` and `func() {…}()` give what is inside them.
        let Some(callee) = callee else {
            return args.into_iter().flatten().next();
        };
        Some(self.push(Step::Call(Call {
            callee,
            args,
            line: place,
        })))
    }

    fn is_message(&self, call: Node<'_>) -> bool {
        let Some((Some(on), name)) = call_name(call, self.source) else {
            return false;
        };
        let package = text(on, self.source);
        MESSAGE_METHODS.contains(&name) || MESSAGES.contains(&package)
    }
}
