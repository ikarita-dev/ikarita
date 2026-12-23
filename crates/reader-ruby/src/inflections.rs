//! The calls of `config/initializers/inflections.rb` as data (27e, "The
//! inflection rules"): `inflect.irregular "a", "b"`, `inflect.uncountable
//! "a"` and `inflect.acronym "A"` with literal words. A rule with a
//! regular expression, or a call whose words are not literal, is not read:
//! the entry `inflection rules that the map cannot read`, at its line.

use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{NotLookedFor, Place};

use crate::entries::{INFLECTIONS, entry};
use crate::parse::{Arg, DslFile};
use crate::routes::word;

/// The methods of the inflections of Rails that change a rule.
const RULES: [&str; 7] = [
    "irregular",
    "uncountable",
    "acronym",
    "plural",
    "singular",
    "human",
    "clear",
];

/// The rules of an App with the calls of its file, and the entries.
pub(crate) fn read(path: &str, file: &DslFile) -> (Inflections, Vec<NotLookedFor>) {
    let mut rules = Inflections::default();
    let mut entries = Vec::new();
    for call in &file.calls {
        if call.receiver.is_none() || !RULES.contains(&call.method.as_str()) {
            continue;
        }
        let words: Option<Vec<String>> = call
            .args
            .iter()
            .flat_map(|arg| match arg {
                Arg::List(items) => items.iter().map(word).collect(),
                other => vec![word(other)],
            })
            .collect();
        let read = match (call.method.as_str(), words.as_deref()) {
            ("irregular", Some([one, many])) => {
                rules.add_irregular(one, many);
                true
            }
            ("uncountable", Some(list)) if !list.is_empty() => {
                for one in list {
                    rules.add_uncountable(one);
                }
                true
            }
            ("acronym", Some([one])) => {
                rules.add_acronym(one);
                true
            }
            _ => false,
        };
        if !read {
            entries.push(entry(INFLECTIONS, Some(Place::line(path, call.line))));
        }
    }
    (rules, entries)
}

#[cfg(test)]
mod tests {
    use super::read;
    use crate::parse::RbParser;

    #[test]
    fn the_literal_calls_are_read_and_a_regular_expression_is_an_entry() {
        let file = RbParser::new().expect("parser").dsl(
            "ActiveSupport::Inflector.inflections(:en) do |inflect|\n  inflect.irregular \"campus\", \"campuses\"\n  inflect.uncountable %w[staff kit]\n  inflect.acronym \"API\"\n  inflect.plural(/^(ox)$/i, '\\1en')\nend\n",
        );
        let (rules, entries) = read("config/initializers/inflections.rb", &file);
        assert_eq!(rules.singular("campuses"), "campus");
        assert_eq!(rules.plural("kit"), "kit");
        assert_eq!(rules.camel("api_key"), "APIKey");
        let lines: Vec<Option<u32>> = entries
            .iter()
            .map(|e| e.place.as_ref().and_then(|p| p.line))
            .collect();
        assert_eq!(lines, [Some(5)]);
    }
}
