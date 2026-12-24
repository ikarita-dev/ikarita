use crate::parse::{Link, Value};

/// The keys of the options of a route that are no pattern of a key.
const PLAIN: [&str; 7] = [
    "pass",
    "persist",
    "routeClass",
    "_name",
    "_ext",
    "_middleware",
    "multibytePattern",
];

/// What the options of a route let it answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Limits {
    /// The words of a pattern such as `orders|items`.
    controllers: Option<Vec<String>>,
    actions: Option<Vec<String>>,
    /// True for a pattern, a host or a condition.
    some: bool,
}

/// The words of a pattern that is a list of words.
fn words(pattern: &str) -> Option<Vec<String>> {
    let is_word = |word: &str| {
        !word.is_empty()
            && word
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
    };
    let list: Vec<&str> = pattern.split('|').collect();
    list.iter()
        .all(|word| is_word(word))
        .then(|| list.into_iter().map(str::to_owned).collect())
}

impl Limits {
    /// The limits of the third argument of `connect` and of the calls after
    /// it.
    pub(super) fn of(options: Option<&Value>, after: &[Link]) -> Self {
        let mut limits = Limits::default();
        if let Some(options) = options {
            limits.add(options);
        }
        for link in after.iter().take_while(|link| link.name != "connect") {
            match link.name.as_str() {
                "setPatterns" => match link.args.first() {
                    Some(patterns) => limits.add(&patterns.value),
                    None => limits.some = true,
                },
                "setHost" => limits.some = true,
                _ => {}
            }
        }
        limits
    }

    /// The limits of the item routes of a resource: its identifier has a
    /// pattern.
    pub(super) fn identifier() -> Self {
        Limits {
            some: true,
            ..Limits::default()
        }
    }

    fn add(&mut self, options: &Value) {
        if !matches!(options, Value::List(_)) {
            self.some = true;
        }
        for item in options.items() {
            let Some(key) = item.key.as_deref().filter(|key| !PLAIN.contains(key)) else {
                continue;
            };
            self.some = true;
            let list = item.value.text().and_then(words);
            match key {
                "controller" => self.controllers = list,
                "action" => self.actions = list,
                _ => {}
            }
        }
    }

    /// True for a route that answers each request of its path.
    pub(super) fn is_open(&self) -> bool {
        !self.some
    }

    pub(super) fn controller(&self, word: &str) -> bool {
        has(self.controllers.as_deref(), word)
    }

    pub(super) fn action(&self, word: &str) -> bool {
        has(self.actions.as_deref(), word)
    }
}

fn has(list: Option<&[String]>, word: &str) -> bool {
    list.is_none_or(|list| list.iter().any(|known| known == word))
}
