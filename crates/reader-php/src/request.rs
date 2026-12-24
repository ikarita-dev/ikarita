//! The path of a request in a CakePHP app and in a Laravel app (33a, 33b):
//! the way in, the code that answers, the data, the pages and the files for
//! the browser, with the lines between them.

use std::collections::BTreeMap;

use ikarita_model::{PartFact, Place, StableName};

use crate::paths::at_or_below;

mod folders;
mod lines;
mod settings;
mod stations;
mod templates;

pub(crate) use folders::add as add_folders;
pub(crate) use lines::{shown, uses};
pub(crate) use stations::{add as add_stations, is_mailer};

/// True for a file in a folder of templates that is a part of the map.
pub(crate) fn is_template(run: &crate::run::Run, path: &str) -> bool {
    let app = run.apps.owner(path).map(|at| &run.apps.list[at]);
    app.is_some_and(|app| folders::is_template(app, path))
}

/// The parts of one App that a request needs. An App of another framework
/// has none.
#[derive(Default)]
pub(crate) struct Folders {
    /// The file or the folder that gives the routes, and its part.
    pub way_in: Option<(String, StableName)>,
    /// The folder of the settings.
    pub config: Option<(String, StableName)>,
    /// Each folder of templates.
    pub templates: BTreeMap<String, StableName>,
    /// The folder of the templates of the App itself.
    pub pages: Option<StableName>,
}

impl Folders {
    /// The part that holds a file of the routes, else `app`.
    pub(crate) fn holder(&self, path: &str, app: &StableName) -> StableName {
        match &self.way_in {
            // The files that `routes.php` loads are in the folder `routes`.
            Some((own, part)) if at_or_below(own.trim_end_matches(".php"), path) || own == path => {
                part.clone()
            }
            _ => app.clone(),
        }
    }
}

/// What the routes and the views say, beside the entry points.
#[derive(Default)]
pub(crate) struct Passes {
    pub answers: Vec<Answer>,
    pub shows: Vec<Shows>,
}

/// One route with the file that answers it.
pub(crate) struct Answer {
    pub app: usize,
    pub label: String,
    /// The place of the route in the file of the routes.
    pub place: Place,
    /// The file of the class.
    pub file: String,
}

/// One view that code shows.
pub(crate) struct Shows {
    pub app: usize,
    /// The part of the code.
    pub from: StableName,
    pub place: Place,
    /// The path of the template, and its name.
    pub page: String,
    pub label: String,
    pub mail: bool,
}

/// The part of a list with this name.
fn find<'p>(parts: &'p mut [PartFact], name: &StableName) -> Option<&'p mut PartFact> {
    parts.iter_mut().find(|part| &part.name == name)
}

#[cfg(test)]
mod tests;
