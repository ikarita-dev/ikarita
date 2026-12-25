//! The views that the code shows (33h), from the method that shows each one.

use ikarita_model::Stop;

use super::Steps;
use super::follow::Follow;

pub(super) fn of_code(follow: &Follow<'_>, steps: &mut Steps) {
    for shows in &follow.pages.shows {
        let path = &shows.place.path;
        let line = shows.place.line.unwrap_or(1);
        let Some(class) = follow.classes.get(path) else {
            continue;
        };
        let members = class.file.inside.members.iter();
        let member = members
            .filter(|own| !own.name.is_empty() && !own.scope)
            .find(|own| (own.first..=own.last).contains(&line));
        // An action with no method shows the view of its name.
        let name = member.map_or_else(
            || {
                let file = shows.page.rsplit('/').next().unwrap_or_default();
                file.split('.').next().unwrap_or_default().to_owned()
            },
            |own| own.name.clone(),
        );
        steps.add(&Stop::member(path, &name), Stop::file(&shows.page), true);
    }
}
