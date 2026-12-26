//! What the path of a request leaves out in a CakePHP app and in a Laravel app (33b, D788): a person who reads the addresses of a class must know that one can be missing.

use ikarita_model::{NotFollowed, StableName};

use super::Context;
use crate::apps::Source;
use crate::parse::SiteKind;

/// The methods that declare a relation from one table or model to another
/// one, in lowercase: the first four are of the two frameworks.
const RELATIONS: [&str; 11] = [
    "belongsto",
    "belongstomany",
    "hasmany",
    "hasone",
    "hasmanythrough",
    "hasonethrough",
    "morphedbymany",
    "morphmany",
    "morphone",
    "morphto",
    "morphtomany",
];

/// One sentence for each App whose requests the map follows and that has
/// such a way. `apps` are the names of the Apps, in their order.
pub(crate) fn not_followed(context: &Context<'_>, apps: &[StableName]) -> Vec<NotFollowed> {
    let mut found = Vec::new();
    for (at, app) in context.run.apps.list.iter().enumerate() {
        let mut members = context.kept[at]
            .iter()
            .filter_map(|path| context.files.code(path))
            .flat_map(|file| &file.inside.members);
        let related = members.any(|member| {
            let names = member.names.iter();
            names
                .into_iter()
                .any(|(kind, name)| *kind == SiteKind::Member && RELATIONS.contains(&name.as_str()))
        });
        let ways = match (&app.source, related) {
            (Source::Cake, true) => "an association of another table",
            (Source::Laravel, true) => "a relation of another model, an event, a queue or a facade",
            (Source::Laravel, false) => "an event, a queue or a facade",
            _ => continue,
        };
        found.push(NotFollowed {
            app: apps[at].clone(),
            ending: ".php".to_owned(),
            text: format!("An address that uses it only through {ways} is not in this list."),
            gaps: Vec::new(),
        });
    }
    found
}
