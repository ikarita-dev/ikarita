//! The steps from a method to the pages that it shows, and from a template to what it names (33b, "Release C").

use ikarita_model::{ReaderError, Stop};

use super::Passes;
use super::folders::is_template;
use super::steps::{Context, Steps};
use super::templates::{self, Named, component};
use crate::engine::LIMIT;
use crate::paths::in_folder;

/// The pages that the methods show. The page of the name of a method is not
/// sure when the method also shows another one.
pub(super) fn of_pages(context: &Context<'_>, passes: &Passes, steps: &mut Steps) {
    for shows in &passes.shows {
        let path = shows.place.path.as_str();
        let (Some(file), Some(line)) = (context.files.code(path), shows.place.line) else {
            continue;
        };
        let Some(member) = file.inside.at(line) else {
            continue;
        };
        let by_name = |line: u32| {
            let mut methods = file.decls.iter().flat_map(|decl| &decl.methods);
            methods.any(|method| method.line == line)
        };
        let other = passes.shows.iter().any(|other| {
            let line = other.place.line.unwrap_or(0);
            other.place.path == path
                && (member.first..=member.last).contains(&line)
                && !by_name(line)
        });
        let sure = !(by_name(line) && other);
        steps.add(
            Stop::member(path, &member.name),
            Stop::file(&shows.page),
            sure,
        );
    }
}

/// What each template names: other templates, and files for the browser.
pub(super) fn of_templates(
    context: &Context<'_>,
    at: usize,
    steps: &mut Steps,
) -> Result<(), ReaderError> {
    let app = &context.run.apps.list[at];
    for path in &context.kept[at] {
        context.livewire.steps(at, path, steps);
    }
    for path in context.repo.iter().filter(|path| is_template(app, path)) {
        let text = context.files.bytes(path, LIMIT)?;
        for (_, named) in templates::of(app, path, &String::from_utf8_lossy(&text)) {
            if let Some(called) = component(&named) {
                let found = context.livewire.find(at, called)?;
                for own in &found {
                    let to = context.livewire.stop(own);
                    steps.add(Stop::file(path), to, found.len() == 1);
                }
                continue;
            }
            let found = named.into_iter().find_map(|named| match named {
                Named::Component(_) => None,
                Named::Template(to) => context.holds(&to).then_some(to),
                Named::Browser(to) => {
                    let to = in_folder(app.web.as_deref()?, &to);
                    context.holds(&to).then_some(to)
                }
            });
            if let Some(to) = found {
                steps.add(Stop::file(path), Stop::file(&to), true);
            }
        }
    }
    Ok(())
}
