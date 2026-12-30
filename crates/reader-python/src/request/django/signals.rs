//! The functions that Django runs when a row is saved or removed: `@receiver`
//! and `post_save.connect(…)`.

use super::super::code::{Id, Value};
use super::super::outline::{Call, Ex};
use super::kinds::{Kind, Kinds};

const SENT: &str = "django.db.models.signals.";

/// One function of a signal.
#[derive(Debug)]
struct Heard {
    signal: String,
    /// The model that it hears; none for each model.
    of: Option<usize>,
    to: Id,
}

#[derive(Debug, Default)]
pub(super) struct Signals {
    all: Vec<Heard>,
}

impl Signals {
    pub(super) fn new<'r>(kinds: &Kinds<'_, 'r>) -> Self {
        let mut found = Signals::default();
        let code = kinds.code;
        for id in code.functions() {
            let own = code.function(id);
            let around = Id {
                file: id.file,
                at: own.around,
            };
            for ex in &own.decorators {
                if let Ex::Call(call) = ex
                    && call.callee.last() == "receiver"
                    && let Some(first) = call.args.first()
                {
                    let all = match first {
                        Ex::List(all) => all.iter().collect(),
                        one => vec![one],
                    };
                    for signal in all {
                        found.add(kinds, signal, call, id, around);
                    }
                }
            }
            let mut front: Vec<&'r Ex> = own.runs.iter().collect();
            while let Some(ex) = front.pop() {
                front.extend(ex.inner());
                if let Ex::Call(call) = ex
                    && let Ex::Field(signal, name) = &call.callee
                    && name == "connect"
                    && let Some(first) = call.at(0, "receiver")
                    && let Some(Value::Function(to)) = code.value(first, id, 0)
                {
                    found.add(kinds, signal, call, to, id);
                }
            }
        }
        found
    }

    fn add<'r>(
        &mut self,
        kinds: &Kinds<'_, 'r>,
        signal: &'r Ex,
        call: &'r Call,
        to: Id,
        scope: Id,
    ) {
        let Some(Value::Lib(full)) = kinds.code.value(signal, scope, 0) else {
            return;
        };
        let Some(signal) = full.strip_prefix(SENT) else {
            return;
        };
        let of = match call.of("sender") {
            None => None,
            Some(ex) => match kinds.of(ex, scope, None) {
                Some(Kind::Model(model)) => Some(model),
                // `sender=settings.AUTH_USER_MODEL`.
                _ if ex.last() == "AUTH_USER_MODEL" => Some(kinds.models.user),
                _ => return,
            },
        };
        self.all.push(Heard {
            signal: signal.to_owned(),
            of,
            to,
        });
    }

    /// The functions that hear one of these signals of a model, each with true
    /// when it hears all the models.
    pub(super) fn sent(
        &self,
        model: usize,
        names: &'static [&'static str],
    ) -> impl Iterator<Item = (Id, bool)> {
        self.all
            .iter()
            .filter(move |own| own.of.is_none_or(|of| of == model))
            .filter(move |own| names.contains(&own.signal.as_str()))
            .map(|own| (own.to, own.of.is_none()))
    }

    /// The row that each function gets, when all its signals are of one model.
    pub(super) fn rows(&self) -> Vec<(Id, usize)> {
        let one = |to: Id| {
            let mut own = self.all.iter().filter(|own| own.to == to);
            let first = own.next()?.of?;
            own.all(|own| own.of == Some(first)).then_some((to, first))
        };
        self.all.iter().filter_map(|own| one(own.to)).collect()
    }
}
