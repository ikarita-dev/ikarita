//! The path of a request in a Rails app and in a Rails engine (33f): the way
//! in, the controllers, the models, the views and the files for the browser,
//! with the lines between them. The forms are the ones of 33b.

use std::collections::BTreeMap;

use ikarita_model::{PartFact, Place, StableName};

use crate::apps::App;
use crate::paths::{at_or_below, below, file_name, in_folder};
use crate::run::Run;
use crate::word::is_rails;

mod folders;
mod lines;
mod pages;
mod stations;
mod steps;
mod templates;
mod views;

pub(crate) use folders::add as add_folders;
pub(crate) use lines::{Lines, lines};
pub(crate) use pages::Pages;
pub(crate) use stations::add as add_stations;
pub(crate) use steps::facts as steps;
pub(crate) use views::Views;

/// The parts of one App that a request needs; an App with no Rails has none.
#[derive(Default)]
pub(crate) struct Folders {
    /// `config/routes.rb`.
    pub way_in: Option<StableName>,
    /// Each folder of views.
    pub views: BTreeMap<String, StableName>,
    /// `app/assets`.
    pub assets: Option<StableName>,
}

/// One route with the controller that answers it.
pub(crate) struct Answer {
    pub app: usize,
    pub label: String,
    /// The place of the route in a file of the routes.
    pub place: Place,
    /// The file of the controller, and the App that has it.
    pub file: String,
    pub at: usize,
    pub action: Option<String>,
}

/// One view that a controller or a mailer shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shows {
    pub app: usize,
    /// The file of the code, with the line that shows it.
    pub place: Place,
    /// The path of the view, and its path in the folder of the views.
    pub page: String,
    pub label: String,
    pub mail: bool,
    /// The view of the layout around it.
    pub layout: Option<String>,
}

/// The folder of the views of an App.
pub(crate) fn views_of(app: &App) -> String {
    in_folder(&app.folder, "app/views")
}

/// True for a view of an App, not a hidden file.
pub(crate) fn is_view(app: &App, path: &str) -> bool {
    let views = views_of(app);
    at_or_below(&views, path)
        && !below(&views, path)
            .split('/')
            .any(|name| name.starts_with('.'))
}

/// True for a view of a Rails app or engine: its folder is a part, whatever
/// its name is (`app/views/tests/`).
pub(crate) fn is_template(run: &Run, at: usize, path: &str) -> bool {
    is_rails(run.words[at].word) && is_view(&run.apps.list[at], path)
}

/// True for a file of the routes: `config/routes.rb` and `config/routes/`.
fn is_route(app: &App, path: &str) -> bool {
    path == in_folder(&app.folder, "config/routes.rb")
        || (at_or_below(&in_folder(&app.folder, "config/routes"), path)
            && file_name(path).ends_with(".rb"))
}

/// The part of a list with this name.
fn find<'p>(parts: &'p mut [PartFact], name: &StableName) -> Option<&'p mut PartFact> {
    parts.iter_mut().find(|part| &part.name == name)
}
