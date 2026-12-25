//! The view that each action shows (33f): the one that the action names, or
//! the one with the name of the action, as Rails does.

use std::collections::BTreeSet;

use ikarita_model::Place;

use super::views::{Level, format, levels};
use super::{Shows, Views};
use crate::apps::App;
use crate::child::RbFiles;
use crate::index::Index;
use crate::parse::{Def, RbFile, ShownKind, ShownName};
use crate::paths::{at_or_below, in_folder};

/// The pages of one App, from its controllers and its mailers.
pub(crate) struct Pages<'a> {
    pub at: usize,
    pub app: &'a App,
    pub index: &'a Index,
    pub views: Views<'a>,
    pub shows: Vec<Shows>,
    /// Each page of HTML or of an e-mail with the layout around it.
    pub layouts: BTreeSet<(String, String)>,
}

/// How sure a name is the page of its action: a lower number wins.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Always,
    ByName,
    Sometimes,
    Partial,
}

impl<'a> Pages<'a> {
    pub(crate) fn new(repo: &'a [String], at: usize, app: &'a App, index: &'a Index) -> Self {
        Pages {
            at,
            app,
            index,
            views: Views::new(repo, app),
            shows: Vec::new(),
            layouts: BTreeSet::new(),
        }
    }

    fn is_mailer(&self, path: &str) -> bool {
        at_or_below(&in_folder(&self.app.folder, "app/mailers"), path)
    }

    /// The views that one method shows, the page of the action first.
    fn of_method(
        &self,
        levels: &[Level<'_>],
        file: Option<&RbFile>,
        def: &Def,
    ) -> Vec<(Rank, u32, &'a str)> {
        let folders: Vec<&str> = levels.iter().map(|level| level.prefix.as_str()).collect();
        let named: Vec<&ShownName> = file
            .iter()
            .flat_map(|file| &file.shown)
            .filter(|shown| (def.line..=def.last).contains(&shown.line))
            .collect();
        let mail = |kind| named.iter().find(|shown| shown.kind == kind);
        let mail_name = mail(ShownKind::MailName).map_or(&def.name, |shown| &shown.name);
        let mail_path = mail(ShownKind::MailPath).map(|shown| shown.name.as_str());
        let by_name = self.views.of(
            ShownKind::Template,
            mail_name,
            mail_path.as_ref().map_or(&folders, std::slice::from_ref),
        );
        let mut found: Vec<(Rank, u32, &'a str)> = Vec::new();
        let always = |shown: &&&ShownName| shown.kind == ShownKind::Template && shown.always;
        if !named.iter().any(|shown| always(&shown)) {
            found.extend(by_name.iter().map(|path| (Rank::ByName, def.line, *path)));
        }
        for shown in named {
            let rank = match shown.kind {
                ShownKind::Template if shown.always => Rank::Always,
                ShownKind::Template => Rank::Sometimes,
                ShownKind::Partial => Rank::Partial,
                _ => continue,
            };
            let mut views = self.views.of(shown.kind, &shown.name, &folders).to_vec();
            // `format.json { render :show }` shows no view of HTML.
            if let Some(wanted) = &shown.format {
                views.retain(|path| ["", wanted.as_str()].contains(&format(path)));
            }
            found.extend(views.iter().map(|path| (rank, shown.line, *path)));
        }
        // A stable sort: the view of HTML stays before the other formats.
        found.sort_by_key(|(rank, ..)| *rank);
        found
    }

    /// Adds the views of one controller or mailer.
    pub(crate) fn add(&mut self, files: &RbFiles, path: &str) {
        let levels = levels(self.app, self.index, files, path);
        let Some(file) = levels.first().and_then(|level| level.file) else {
            return;
        };
        let mut found: Vec<(u32, &'a str)> = Vec::new();
        for def in &file.defs {
            let views = self.of_method(&levels, Some(file), def);
            found.extend(views.into_iter().map(|(_, line, view)| (line, view)));
        }
        self.show(&levels, path, found);
    }

    fn show(&mut self, levels: &[Level<'_>], path: &str, found: Vec<(u32, &'a str)>) {
        let mail = self.is_mailer(path);
        for (line, view) in found {
            if let Some(layout) = self.layout(levels, view, mail) {
                self.layouts.insert((view.to_owned(), layout.to_owned()));
            }
            self.shows.push(Shows {
                app: self.at,
                place: Place::line(path, line),
                page: view.to_owned(),
                label: self.views.label(view).to_owned(),
                mail,
            });
        }
    }

    /// The page of a route (33a, "The routes"). An action with no method is
    /// the view of its name: Rails shows it, too.
    pub(crate) fn of_action(
        &mut self,
        files: &RbFiles,
        path: &str,
        action: &str,
    ) -> Option<String> {
        let levels = levels(self.app, self.index, files, path);
        let file = levels.first()?.file?;
        if let Some(def) = file.defs.iter().find(|def| def.name == action) {
            let (_, _, view) = *self.of_method(&levels, Some(file), def).first()?;
            return Some(self.views.label(view).to_owned());
        }
        let folders: Vec<&str> = levels.iter().map(|level| level.prefix.as_str()).collect();
        let views = self.views.of(ShownKind::Template, action, &folders);
        let first = *views.first()?;
        let line = file.decls.first().map_or(1, |decl| decl.line);
        let known = |show: &Shows| show.page == first && show.place.path == path;
        if !self.shows.iter().any(known) {
            self.show(
                &levels,
                path,
                views.iter().map(|view| (line, *view)).collect(),
            );
        }
        Some(self.views.label(first).to_owned())
    }

    /// The views of an action that a class above has: Rails looks for them in
    /// the folder of the class of the route first. Each one has its layout.
    pub(super) fn of_class_above(
        &self,
        files: &RbFiles,
        path: &str,
        action: &str,
    ) -> Vec<(&'a str, Option<&'a str>)> {
        let levels = levels(self.app, self.index, files, path);
        let mut own = levels.iter().enumerate().filter_map(|(at, level)| {
            let file = level.file?;
            let def = file.defs.iter().find(|def| def.name == action)?;
            Some((at, file, def))
        });
        let Some((at, file, def)) = own.next() else {
            return Vec::new();
        };
        if at == 0 {
            return Vec::new();
        }
        let views = self.of_method(&levels, Some(file), def).into_iter();
        views
            .map(|(_, _, view)| (view, self.layout(&levels, view, false)))
            .collect()
    }

    /// The layout around a view: the one that the class or a class above it
    /// names, else the one with the name of the class (Rails does the same).
    fn layout(&self, levels: &[Level<'_>], view: &str, mail: bool) -> Option<&'a str> {
        let own = format(view);
        let is_partial = view.rsplit('/').next()?.starts_with('_');
        if is_partial || !(matches!(own, "" | "html") || (mail && own == "text")) {
            return None;
        }
        for level in levels {
            let named = level.file.and_then(|file| {
                let mut shown = file.shown.iter().rev();
                shown.find(|s| matches!(s.kind, ShownKind::Layout | ShownKind::OpenLayout))
            });
            let name = match named {
                Some(shown) if shown.kind == ShownKind::Layout => &shown.name,
                Some(_) => return None,
                None => &level.prefix,
            };
            let html = |format: &str| matches!(format, "" | "html");
            let views = self.views.named(&format!("layouts/{name}")).iter();
            let mut same = views.filter(|path| {
                let found = format(path);
                found == own || (html(found) && html(own))
            });
            match same.next() {
                Some(path) => return Some(path),
                None if named.is_some() => return None,
                None => {}
            }
        }
        None
    }
}
