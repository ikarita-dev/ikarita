//! The stations of a Rails app (33f), each one from a fact: a route that a
//! controller answers, a class of Active Record, a view that a controller
//! shows, a file that a view loads.

use ikarita_model::{FactKind, PartFact, STATIC_FOLDER, StableName, Station, UsesTarget};

use super::{Answer, Folders, Lines, Pages, find};
use crate::child::RbFiles;
use crate::index::Index;
use crate::parts::name;
use crate::paths::{at_or_below, in_folder};

/// The base classes of the data, with the ones of the gems that Rails apps
/// use in place of Active Record.
const MODELS: [&str; 2] = ["ActiveRecord::Base", "Sequel::Model"];
/// The module of Mongoid that a class of the data includes.
const DOCUMENT: &str = "Mongoid::Document";
/// The most base classes above a class that count.
const BASES: usize = 16;

/// Gives the parts of each App their stations. An App with a way in that no
/// controller of the App answers has none.
pub(crate) fn add(
    files: &RbFiles,
    kept: &[Vec<&str>],
    folders: &[Folders],
    pages: &[Pages<'_>],
    answers: &[Answer],
    lines: &Lines,
    parts: &mut [PartFact],
) {
    for (own, pages) in folders.iter().zip(pages) {
        let folder = |path: &str| in_folder(&pages.app.folder, path);
        let controllers = folder("app/controllers");
        let mut mine = answers.iter().filter(|answer| answer.app == pages.at);
        let is_answered = mine.any(|answer| at_or_below(&controllers, &answer.file));
        let Some(way_in) = own.way_in.as_ref().filter(|_| is_answered) else {
            continue;
        };
        let of_folder = |path: &str| StableName::of_path(&crate::kinds::RUBY_FOLDER, path).ok();
        let models = folder("app/models");
        let has_model = kept[pages.at]
            .iter()
            .any(|path| at_or_below(&models, path) && is_model(files, pages.index, path));
        let shows = pages.shows.iter().any(|shows| !shows.mail);
        let page = own.views.get(&pages.views.root).filter(|_| shows);
        let mut stations = vec![
            (Some(way_in.clone()), Station::WayIn),
            (of_folder(&controllers), Station::Answer),
            (of_folder(&models).filter(|_| has_model), Station::Data),
            (page.cloned(), Station::Page),
        ];
        // The files for the browser: the code that the views load, else the
        // assets that they load, else the folder that the app serves. The
        // core gives the station to a folder of the reader of JavaScript.
        let mine = |from: &StableName| own.views.values().any(|view| view == from);
        let has_code = lines
            .shown
            .iter()
            .any(|shown| shown.fact == FactKind::LoadsScript && mine(&shown.from));
        if page.is_some() && !has_code {
            let loads = |part: &StableName| {
                lines.uses.iter().any(|line| {
                    let to = matches!(&line.target, UsesTarget::Part(to) if to == part);
                    to && line.fact == FactKind::LoadsScript && mine(&line.from)
                })
            };
            let public = name(&STATIC_FOLDER, &folder("public")).ok();
            let assets = own.assets.clone().filter(loads);
            stations.push((assets.or(public), Station::Browser));
        }
        for (name, station) in stations {
            if let Some(part) = name.and_then(|name| find(parts, &name)) {
                part.stations.push(station);
                part.stations.sort_unstable();
            }
        }
    }
}

/// True for a file whose class is one of the data, also through a base class
/// of the app.
fn is_model(files: &RbFiles, index: &Index, path: &str) -> bool {
    let mut own = path;
    for _ in 0..BASES {
        let Some(file) = files.code(own) else {
            return false;
        };
        let document = |name: &str| name.trim_start_matches("::") == DOCUMENT;
        if file.references.iter().any(|found| document(&found.name)) {
            return true;
        }
        let Some(decl) = file.decls.iter().find(|decl| decl.superclass.is_some()) else {
            return false;
        };
        let base = decl.superclass.as_deref().unwrap_or_default();
        if MODELS.contains(&base.trim_start_matches("::")) {
            return true;
        }
        let outer = decl
            .name
            .rsplit_once("::")
            .map(|(outer, _)| outer.to_owned());
        match index.resolve(base, outer.as_slice()) {
            Some(up) if up != own => own = up,
            _ => return false,
        }
    }
    false
}
