//! The calls of `config/initializers/inflections.rb` as data (27e, "The
//! inflection rules"): `inflect.irregular "a", "b"`, `inflect.uncountable
//! "a"` and `inflect.acronym "A"` with literal words. A rule with a
//! regular expression, or a call whose words are not literal, is not read:
//! the entry `inflection rules that the map cannot read`, at its line.

use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{NotLookedFor, Place, ReaderError};

use crate::child::{Kind, RbFiles, Read};
use crate::entries::{INFLECTIONS, entry};
use crate::parse::{Arg, DslFile};
use crate::paths::in_folder;
use crate::routes::word;
use crate::run::Run;
use crate::word::is_rails;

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

/// The inflection rules of each App: the defaults, and the calls of
/// `config/initializers/inflections.rb` of a Rails app (27e).
pub(crate) fn of_apps(
    repo: &[String],
    run: &Run,
    files: &mut RbFiles,
    list: &mut Vec<NotLookedFor>,
) -> Result<Vec<Inflections>, ReaderError> {
    let mut all = Vec::with_capacity(run.apps.list.len());
    for (at, app) in run.apps.list.iter().enumerate() {
        let path = in_folder(&app.folder, "config/initializers/inflections.rb");
        let rails = is_rails(run.words[at].word);
        if !rails || repo.binary_search(&path).is_err() {
            all.push(Inflections::default());
            continue;
        }
        match files.read(&path, Kind::Dsl)? {
            Read::Dsl(file) => {
                let (rules, entries) = read(&path, file);
                list.extend(entries);
                all.push(rules);
            }
            _ => all.push(Inflections::default()),
        }
    }
    Ok(all)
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
