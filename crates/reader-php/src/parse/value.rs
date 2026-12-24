use serde::{Deserialize, Serialize};

pub(crate) use ikarita_model::HOLE;

/// Where a path of a route file starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Root {
    /// `__DIR__`, this many folders up.
    Dir(u32),
    /// `base_path()`: the App folder.
    App,
}

/// The value of an expression, as far as the text of the code gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Value {
    /// A text, with `HOLE` for each part that is not fixed.
    Text(String),
    /// A path from a folder of the repository.
    Path(Root, String),
    /// The full name of `X::class`.
    Class(String),
    List(Vec<Item>),
    /// The expressions of the statements of a function, also of each branch
    /// of an `if`.
    Closure(Vec<Value>),
    Chain(Chain),
    Other,
}

/// One item of an array.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Item {
    pub key: Option<String>,
    pub value: Value,
    pub line: u32,
}

/// `A::b(…)->c(…)`: its start and its calls in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Chain {
    pub base: Base,
    pub links: Vec<Link>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Base {
    /// The full name of the class of a static call.
    Class(String),
    /// `$name`, or the property `$this->name`.
    Var(String),
    /// `new X(…)`: the first link holds the arguments.
    New(String),
    /// A function: the first link is its call.
    Free,
    Other,
}

/// One call of a chain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Link {
    pub name: String,
    pub args: Vec<Arg>,
    pub line: u32,
    /// The call as the code writes it, when it sets the time of a schedule.
    pub written: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Arg {
    pub name: Option<String>,
    pub value: Value,
}

impl Value {
    /// The text when each part of it is fixed.
    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            Value::Text(text) if !text.contains(HOLE) => Some(text),
            _ => None,
        }
    }

    /// A list of fixed texts.
    pub(crate) fn list_of(texts: &[String]) -> Value {
        Value::List(
            texts
                .iter()
                .map(|text| Item {
                    key: None,
                    value: Value::Text(text.clone()),
                    line: 0,
                })
                .collect(),
        )
    }

    /// The text with its holes; one hole for each other value.
    pub(crate) fn open(&self) -> String {
        match self {
            Value::Text(text) => text.clone(),
            _ => HOLE.to_string(),
        }
    }

    pub(crate) fn items(&self) -> &[Item] {
        match self {
            Value::List(items) => items,
            _ => &[],
        }
    }

    /// The value of a key of an array.
    pub(crate) fn key(&self, name: &str) -> Option<&Value> {
        self.items()
            .iter()
            .find(|item| item.key.as_deref() == Some(name))
            .map(|item| &item.value)
    }

    /// The fixed texts of a text or of a list.
    pub(crate) fn texts(&self) -> Vec<&str> {
        match self {
            Value::List(items) => items.iter().filter_map(|item| item.value.text()).collect(),
            other => other.text().into_iter().collect(),
        }
    }

    /// The expressions of a function.
    pub(crate) fn closure(&self) -> Option<&[Value]> {
        match self {
            Value::Closure(body) => Some(body),
            _ => None,
        }
    }
}

/// The argument with this name, else the one at this place.
pub(crate) fn argument<'a>(args: &'a [Arg], at: usize, name: &str) -> Option<&'a Value> {
    args.iter()
        .find(|arg| arg.name.as_deref() == Some(name))
        .or_else(|| args.get(at).filter(|arg| arg.name.is_none()))
        .map(|arg| &arg.value)
}

impl Link {
    pub(crate) fn arg(&self, at: usize, name: &str) -> Option<&Value> {
        argument(&self.args, at, name)
    }

    pub(crate) fn is(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }
}
