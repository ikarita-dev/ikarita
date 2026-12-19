//! The English inflection rules of Rails (27e, "The inflection rules";
//! D414): one fixed copy of the default rules of Active Support (plural,
//! singular, irregular, uncountable), and the literal `irregular`,
//! `uncountable` and `acronym` calls of `config/initializers/inflections.rb`.
//! Routes and associations name a class by a word: `resources :orders`
//! is `OrdersController`, `has_many :line_items` is `LineItem`.

mod pattern;
mod read;

use pattern::Pattern;
pub(crate) use read::read;

/// The plural rules of Active Support, in the order of their definition:
/// the last rule is tried first.
const PLURALS: [(&str, &str); 21] = [
    ("$", "s"),
    ("s$", "s"),
    ("^(ax|test)is$", "\\1es"),
    ("(octop|vir)us$", "\\1i"),
    ("(octop|vir)i$", "\\1i"),
    ("(alias|status)$", "\\1es"),
    ("(bu)s$", "\\1ses"),
    ("(buffal|tomat)o$", "\\1oes"),
    ("([ti])um$", "\\1a"),
    ("([ti])a$", "\\1a"),
    ("sis$", "ses"),
    ("(?:([^f])fe|([lr])f)$", "\\1\\2ves"),
    ("(hive)$", "\\1s"),
    ("([^aeiouy]|qu)y$", "\\1ies"),
    ("(x|ch|ss|sh)$", "\\1es"),
    ("(matr|vert|ind)(?:ix|ex)$", "\\1ices"),
    ("^(m|l)ouse$", "\\1ice"),
    ("^(m|l)ice$", "\\1ice"),
    ("^(ox)$", "\\1en"),
    ("^(oxen)$", "\\1"),
    ("(quiz)$", "\\1zes"),
];

/// The singular rules of Active Support, in the order of their
/// definition.
const SINGULARS: [(&str, &str); 27] = [
    ("s$", ""),
    ("(ss)$", "\\1"),
    ("(n)ews$", "\\1ews"),
    ("([ti])a$", "\\1um"),
    (
        "((a)naly|(b)a|(d)iagno|(p)arenthe|(p)rogno|(s)ynop|(t)he)(sis|ses)$",
        "\\1sis",
    ),
    ("(^analy)(sis|ses)$", "\\1sis"),
    ("([^f])ves$", "\\1fe"),
    ("(hive)s$", "\\1"),
    ("(tive)s$", "\\1"),
    ("([lr])ves$", "\\1f"),
    ("([^aeiouy]|qu)ies$", "\\1y"),
    ("(s)eries$", "\\1eries"),
    ("(m)ovies$", "\\1ovie"),
    ("(x|ch|ss|sh)es$", "\\1"),
    ("^(m|l)ice$", "\\1ouse"),
    ("(bus)(es)?$", "\\1"),
    ("(o)es$", "\\1"),
    ("(shoe)s$", "\\1"),
    ("(cris|test)(is|es)$", "\\1is"),
    ("^(a)x[ie]s$", "\\1xis"),
    ("(octop|vir)(us|i)$", "\\1us"),
    ("(alias|status)(es)?$", "\\1"),
    ("^(ox)en", "\\1"),
    ("(vert|ind)ices$", "\\1ex"),
    ("(matr)ices$", "\\1ix"),
    ("(quiz)zes$", "\\1"),
    ("(database)s$", "\\1"),
];

/// The irregular words of Active Support.
const IRREGULARS: [(&str, &str); 6] = [
    ("person", "people"),
    ("man", "men"),
    ("child", "children"),
    ("sex", "sexes"),
    ("move", "moves"),
    ("zombie", "zombies"),
];

/// The uncountable words of Active Support.
const UNCOUNTABLES: [&str; 10] = [
    "equipment",
    "information",
    "rice",
    "money",
    "species",
    "series",
    "fish",
    "sheep",
    "jeans",
    "police",
];

/// One rule: its pattern and its replacement.
#[derive(Clone, Debug)]
struct Rule {
    pattern: Pattern,
    replacement: String,
}

/// The rules of one App: the defaults and the calls of its
/// `inflections.rb`. The rules are kept with the last one first.
#[derive(Clone, Debug)]
pub(crate) struct Inflections {
    plurals: Vec<Rule>,
    singulars: Vec<Rule>,
    uncountables: Vec<String>,
    acronyms: Vec<String>,
}

fn rule(pattern: &str, replacement: &str) -> Option<Rule> {
    Some(Rule {
        pattern: Pattern::new(pattern)?,
        replacement: replacement.to_owned(),
    })
}

impl Default for Inflections {
    fn default() -> Self {
        let mut this = Inflections {
            plurals: Vec::new(),
            singulars: Vec::new(),
            uncountables: Vec::new(),
            acronyms: Vec::new(),
        };
        for (pattern, replacement) in PLURALS {
            this.plurals.extend(rule(pattern, replacement));
        }
        for (pattern, replacement) in SINGULARS {
            this.singulars.extend(rule(pattern, replacement));
        }
        for (one, many) in IRREGULARS {
            for (rule, plural) in Self::irregular_rules(one, many) {
                if plural {
                    this.plurals.push(rule);
                } else {
                    this.singulars.push(rule);
                }
            }
        }
        this.plurals.reverse();
        this.singulars.reverse();
        this.uncountables = UNCOUNTABLES.map(str::to_owned).to_vec();
        this
    }
}

/// True for a word that the rules of `irregular` can hold: letters,
/// digits and `_`.
fn is_plain(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl Inflections {
    /// The four rules of an irregular pair, in the order in which
    /// `inflect.irregular` of Rails defines them, each with true for a
    /// plural rule. A word that is not plain gives none.
    fn irregular_rules(one: &str, many: &str) -> Vec<(Rule, bool)> {
        if !is_plain(one) || !is_plain(many) {
            return Vec::new();
        }
        let (s0, srest) = one.split_at(1);
        let (p0, prest) = many.split_at(1);
        // As Rails: the first letter keeps the case of the word.
        let rules: [(String, String, bool); 4] = if s0.eq_ignore_ascii_case(p0) {
            [
                (format!("({s0}){srest}$"), format!("\\1{prest}"), true),
                (format!("({p0}){prest}$"), format!("\\1{prest}"), true),
                (format!("({s0}){srest}$"), format!("\\1{srest}"), false),
                (format!("({p0}){prest}$"), format!("\\1{srest}"), false),
            ]
        } else {
            [
                (format!("{one}$"), many.to_owned(), true),
                (format!("{many}$"), many.to_owned(), true),
                (format!("{one}$"), one.to_owned(), false),
                (format!("{many}$"), one.to_owned(), false),
            ]
        };
        rules
            .into_iter()
            .filter_map(|(pattern, replacement, plural)| {
                rule(&pattern, &replacement).map(|rule| (rule, plural))
            })
            .collect()
    }

    /// Adds an irregular pair of `inflections.rb`: its rules come before
    /// each other rule, as in Rails.
    pub(crate) fn add_irregular(&mut self, one: &str, many: &str) {
        self.uncountables
            .retain(|word| !word.eq_ignore_ascii_case(one) && !word.eq_ignore_ascii_case(many));
        for (rule, plural) in Self::irregular_rules(one, many) {
            if plural {
                self.plurals.insert(0, rule);
            } else {
                self.singulars.insert(0, rule);
            }
        }
    }

    /// Adds an uncountable word.
    pub(crate) fn add_uncountable(&mut self, word: &str) {
        let word = word.to_ascii_lowercase();
        if !self.uncountables.contains(&word) {
            self.uncountables.push(word);
        }
    }

    /// Adds an acronym (`API`).
    pub(crate) fn add_acronym(&mut self, word: &str) {
        if is_plain(word) && !self.acronyms.iter().any(|known| known == word) {
            self.acronyms.push(word.to_owned());
        }
    }

    /// True when the last word of the text is uncountable, as Rails
    /// (`/\b<word>\Z/i`): a word after the start or a character that is
    /// not a letter, a digit or `_`.
    fn uncountable(&self, word: &str) -> bool {
        let lower = word.to_ascii_lowercase();
        self.uncountables.iter().any(|known| {
            lower.strip_suffix(known.as_str()).is_some_and(|before| {
                before
                    .chars()
                    .last()
                    .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
            })
        })
    }

    fn apply(&self, word: &str, rules: &[Rule]) -> String {
        if word.is_empty() || self.uncountable(word) {
            return word.to_owned();
        }
        rules
            .iter()
            .find_map(|rule| rule.pattern.replace(word, &rule.replacement))
            .unwrap_or_else(|| word.to_owned())
    }

    /// The plural of a word (`order` gives `orders`).
    pub(crate) fn plural(&self, word: &str) -> String {
        self.apply(word, &self.plurals)
    }

    /// The singular of a word (`line_items` gives `line_item`).
    pub(crate) fn singular(&self, word: &str) -> String {
        self.apply(word, &self.singulars)
    }

    /// The constant name of a path in snake case, as `camelize` of
    /// Rails: `admin/line_items` gives `Admin::LineItems`, and an acronym
    /// keeps its case (`api_keys` gives `APIKeys` with `API`).
    pub(crate) fn camel(&self, path: &str) -> String {
        path.split('/')
            .map(|segment| {
                segment
                    .split('_')
                    .map(|word| {
                        if let Some(acronym) = self
                            .acronyms
                            .iter()
                            .find(|known| known.eq_ignore_ascii_case(word))
                        {
                            return acronym.clone();
                        }
                        let mut chars = word.chars();
                        chars.next().map_or_else(String::new, |first| {
                            first.to_uppercase().chain(chars).collect()
                        })
                    })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("::")
    }
}

#[cfg(test)]
mod tests;
