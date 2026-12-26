//! The views that the code shows (33h), from the method that shows each one.

use ikarita_model::Stop;

use super::super::Answer;
use super::Steps;
use super::follow::Follow;

/// The views of each action that a route has from a class above.
pub(super) fn of_actions_above(follow: &Follow<'_>, answers: &[&Answer], steps: &mut Steps) {
    for answer in answers {
        let action = answer.action.as_deref().unwrap_or_default();
        let from = Stop::member(&answer.file, action);
        let files = follow.context.files;
        for (view, layout) in follow.pages.of_class_above(files, &answer.file, action) {
            steps.add(&from, Stop::file(view), true);
            if let Some(layout) = layout {
                steps.add(&from, Stop::file(layout), true);
            }
        }
    }
}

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
        let from = Stop::member(path, &name);
        steps.add(&from, Stop::file(&shows.page), true);
        // Another action can show the same view with no layout.
        if let Some(layout) = &shows.layout {
            steps.add(&from, Stop::file(layout), true);
        }
    }
}
