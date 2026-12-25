//! The steps of each request of a Rails app, from its route to the methods,
//! the callbacks, the models and the views that it uses (33h).

use std::collections::{BTreeMap, BTreeSet};

use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{Facts, ReaderError, RouteStart, StepFact, Stop};

use super::templates::{Finder, Named};
use super::views::prefix;
use super::{Answer, Pages, is_view};
use crate::child::{Kind, RbFiles};
use crate::index::Index;
use crate::parse::Member;
use crate::paths::in_folder;
use crate::run::Run;
use crate::word::is_rails;

mod callbacks;
mod classes;
mod follow;
mod limits;
mod names;
mod overridden;
mod shown;

use classes::Classes;
use follow::{Follow, Here};

/// What the steps need of a run.
struct Context<'r> {
    pub repo: &'r [String],
    pub run: &'r Run,
    /// The kept files of each App.
    pub kept: &'r [Vec<&'r str>],
    pub indexes: &'r [Index],
    pub rules: &'r [Inflections],
    pub files: &'r RbFiles,
}

/// The steps without a second one between the same stops.
#[derive(Default)]
struct Steps(BTreeMap<(Stop, Stop), bool>);

impl Steps {
    fn add(&mut self, from: &Stop, to: Stop, sure: bool) {
        if *from != to {
            let known = self.0.entry((from.clone(), to)).or_default();
            *known |= sure;
        }
    }

    /// True when a step starts at this stop. The steps are in the order of
    /// their starts, and no stop is before the one with no text.
    fn starts_at(&self, from: &Stop) -> bool {
        let first = (from.clone(), Stop::file(""));
        let mut after = self.0.range(first..);
        after.next().is_some_and(|((own, _), _)| own == from)
    }
}

/// The views of each Rails app: their Ruby code is read too.
fn views(repo: &[String], run: &Run) -> BTreeSet<String> {
    let apps = run.apps.list.iter().zip(&run.words);
    let apps: Vec<_> = apps.filter(|(_, words)| is_rails(words.word)).collect();
    let own = repo.iter();
    own.filter(|path| apps.iter().any(|(app, _)| is_view(app, path)))
        .cloned()
        .collect()
}

/// The steps of the requests, as facts; no facts with no Rails app.
///
/// # Errors
///
/// `ReadFailed` when a view cannot be read; `Internal` for a path that gives
/// no stable name.
pub(crate) fn facts(
    repo: &[String],
    run: &Run,
    kept: &[Vec<&str>],
    indexes: &[Index],
    rules: &[Inflections],
    files: &mut RbFiles,
    (pages, answers): (&[Pages<'_>], &[Answer]),
) -> Result<Facts, ReaderError> {
    files.read_all(&views(repo, run), Kind::View)?;
    let context = Context {
        repo,
        run,
        kept,
        indexes,
        rules,
        files,
    };
    let (steps, starts) = steps(&context, pages, answers)?;
    Ok(Facts {
        can_reach: !starts.is_empty(),
        steps,
        starts,
        not_followed: limits::not_followed(&context)?,
        ..Facts::default()
    })
}

/// The steps and the starts of the routes of each Rails app and engine.
///
/// # Errors
///
/// `ReadFailed` when a view cannot be read; `Internal` for a path that gives
/// no stable name.
fn steps(
    context: &Context<'_>,
    pages: &[Pages<'_>],
    answers: &[Answer],
) -> Result<(Vec<StepFact>, Vec<RouteStart>), ReaderError> {
    let mut steps = Steps::default();
    let mut starts = Vec::new();
    // The routes whose action is in no class.
    let mut none: BTreeSet<(&str, &str)> = BTreeSet::new();
    for (at, words) in context.run.words.iter().enumerate() {
        if !is_rails(words.word) {
            continue;
        }
        let classes = Classes::new(context, at);
        let mut follow = Follow::new(context, at, &classes, &pages[at]);
        for path in classes.own() {
            follow.class(path, &mut steps);
        }
        shown::of_code(&follow, &mut steps);
        let mut own: Vec<&Answer> = Vec::new();
        for answer in answers.iter().filter(|answer| answer.at == at) {
            let action = answer.action.as_deref().unwrap_or_default();
            // A view with no method is an action too.
            let from = Stop::member(&answer.file, action);
            let has_view = || steps.starts_at(&from);
            if classes.has_action(&answer.file, action) || has_view() {
                own.push(answer);
            } else {
                none.insert((answer.file.as_str(), action));
            }
        }
        callbacks::of_routes(&follow, &own, &mut steps);
        shown::of_actions_above(&follow, &own, &mut steps);
        of_names(context, &follow, &mut steps)?;
        of_views(context, &mut follow, &mut steps)?;
        follow.of_controllers(&mut steps);
    }
    for answer in answers {
        let action = answer.action.as_deref().unwrap_or_default();
        starts.push(RouteStart {
            owner: crate::parts::name(&crate::kinds::RUBY_FILE, &answer.file)?,
            label: answer.label.clone(),
            place: answer.place.clone(),
            way_in: in_folder(
                &context.run.apps.list[answer.app].folder,
                "config/routes.rb",
            ),
            through: Vec::new(),
            to: (!none.contains(&(answer.file.as_str(), action)))
                .then(|| Stop::member(&answer.file, action)),
        });
    }
    let steps = steps.0.into_iter();
    let steps = steps.map(|((from, to), sure)| StepFact { from, to, sure });
    Ok((steps.collect(), starts))
}

/// The steps of the texts in a helper, a model or a job: `partial: "x/y"`
/// and `data: { controller: "menu" }`. The controllers and the mailers have
/// the views of their own folder by the rules of Rails (33f).
fn of_names(
    context: &Context<'_>,
    follow: &Follow<'_>,
    steps: &mut Steps,
) -> Result<(), ReaderError> {
    let finder = finder(follow);
    for path in follow.classes.own() {
        let Some(class) = follow.classes.get(path) else {
            continue;
        };
        // The folder of the views of a controller or a mailer.
        let folder = prefix(follow.pages.app, path).unwrap_or_default();
        let text = context.files.bytes(path)?;
        for (line, named) in finder.of_code(&folder, &String::from_utf8_lossy(&text)) {
            let (Named::View(to) | Named::Browser(to)) = named;
            let mut members = class.file.inside.members.iter();
            let own = members.rfind(|own| own.first <= line && line <= own.last);
            let name = own.map_or("", |own| own.name.as_str());
            steps.add(&Stop::member(path, name), Stop::file(to), true);
        }
    }
    Ok(())
}

fn finder<'f>(follow: &Follow<'f>) -> Finder<'f, 'f> {
    Finder {
        repo: follow.context.repo,
        app: follow.pages.app,
        views: &follow.pages.views,
    }
}

/// The steps of the views: to other views, to the files for the browser, and
/// to what their Ruby code uses.
fn of_views(
    context: &Context<'_>,
    follow: &mut Follow<'_>,
    steps: &mut Steps,
) -> Result<(), ReaderError> {
    let pages = follow.pages;
    let finder = finder(follow);
    for path in context.repo.iter().filter(|path| is_view(pages.app, path)) {
        let from = Stop::file(path);
        let text = context.files.bytes(path)?;
        for (_, named) in finder.of(path, &String::from_utf8_lossy(&text)) {
            let (Named::View(to) | Named::Browser(to)) = named;
            steps.add(&from, Stop::file(to), true);
        }
        let Some(inside) = context.files.view(path) else {
            continue;
        };
        for member in &inside.members {
            follow.member(&Here::view(path, member, &inside.nestings), &from, steps);
        }
    }
    for (page, layout) in &pages.layouts {
        steps.add(&Stop::file(page), Stop::file(layout), true);
    }
    Ok(())
}

/// The first member of a list with a name.
fn named<'m>(members: &'m [Member], name: &str) -> Option<&'m Member> {
    members.iter().find(|member| member.name == name)
}
