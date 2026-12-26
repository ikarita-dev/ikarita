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

/// One view of a method.
struct Found<'f, 'a> {
    rank: Rank,
    line: u32,
    view: &'a str,
    /// The layout that the call names; no text for none.
    layout: Option<&'f str>,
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
    fn of_method<'f>(
        &self,
        levels: &[Level<'_>],
        file: &'f RbFile,
        def: &Def,
    ) -> Vec<Found<'f, 'a>> {
        let folders: Vec<&str> = levels.iter().map(|level| level.prefix.as_str()).collect();
        let named: Vec<&ShownName> = file
            .shown
            .iter()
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
        let mut found = Vec::new();
        // `format.json { render "x" }` says nothing about the other formats.
        let always = |shown: &&&ShownName| {
            shown.kind == ShownKind::Template && shown.always && shown.format.is_none()
        };
        // An action that always redirects or gives data never shows the view of its name.
        if !def.redirects && !named.iter().any(|shown| always(&shown)) {
            found.extend(by_name.iter().map(|view| Found {
                rank: Rank::ByName,
                line: def.line,
                view,
                layout: None,
            }));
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
            found.extend(views.into_iter().map(|view| Found {
                rank,
                line: shown.line,
                view,
                layout: shown.layout.as_deref(),
            }));
        }
        // A stable sort: the view of HTML stays before the other formats.
        found.sort_by_key(|own| own.rank);
        found
    }

    /// Adds the views of one controller or mailer.
    pub(crate) fn add(&mut self, files: &RbFiles, path: &str) {
        let levels = levels(self.app, self.index, files, path);
        let Some(file) = levels.first().and_then(|level| level.file) else {
            return;
        };
        for def in &file.defs {
            let found = self.of_method(&levels, file, def);
            self.show(&levels, path, &def.name, found);
        }
    }

    fn show(&mut self, levels: &[Level<'_>], path: &str, action: &str, found: Vec<Found<'_, 'a>>) {
        let mail = self.is_mailer(path);
        for own in found {
            let (line, view) = (own.line, own.view);
            let layout = self.layout(levels, action, &own, mail);
            if let Some(layout) = layout {
                self.layouts.insert((view.to_owned(), layout.to_owned()));
            }
            self.shows.push(Shows {
                app: self.at,
                place: Place::line(path, line),
                page: view.to_owned(),
                label: self.views.label(view).to_owned(),
                mail,
                layout: layout.map(str::to_owned),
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
            let found = self.of_method(&levels, file, def);
            return Some(self.views.label(found.first()?.view).to_owned());
        }
        let folders: Vec<&str> = levels.iter().map(|level| level.prefix.as_str()).collect();
        let views = self.views.of(ShownKind::Template, action, &folders);
        let first = *views.first()?;
        let line = file.decls.first().map_or(1, |decl| decl.line);
        let known = |show: &Shows| show.page == first && show.place.path == path;
        if !self.shows.iter().any(known) {
            let found = views.iter().map(|view| Found {
                rank: Rank::ByName,
                line,
                view,
                layout: None,
            });
            let found = found.collect();
            self.show(&levels, path, action, found);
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
        let views = self.of_method(&levels, file, def).into_iter();
        views
            .map(|own| (own.view, self.layout(&levels, action, &own, false)))
            .collect()
    }

    /// The layout around a view: the one that the call names, the one that the
    /// class or a class above it names for the action, else the one with the
    /// name of the class (Rails does the same).
    fn layout(
        &self,
        levels: &[Level<'_>],
        action: &str,
        shown: &Found<'_, 'a>,
        mail: bool,
    ) -> Option<&'a str> {
        let view = shown.view;
        let own = format(view);
        let is_partial = view.rsplit('/').next()?.starts_with('_');
        if is_partial || !(matches!(own, "" | "html") || (mail && own == "text")) {
            return None;
        }
        let html = |format: &str| matches!(format, "" | "html");
        let of_name = |name: &str| {
            let name = name.strip_prefix("layouts/").unwrap_or(name);
            let mut views = self.views.named(&format!("layouts/{name}")).iter();
            let same = |path: &&&str| {
                let found = format(path);
                found == own || (html(found) && html(own))
            };
            views.find(same).copied()
        };
        if let Some(name) = shown.layout {
            return of_name(name);
        }
        for level in levels {
            let named = level.file.and_then(|file| {
                let mut shown = file.shown.iter().rev();
                let of_class =
                    |s: &&ShownName| matches!(s.kind, ShownKind::Layout | ShownKind::OpenLayout);
                shown.find(of_class).filter(|own| own.covers(action))
            });
            let name = match named {
                Some(shown) if shown.kind == ShownKind::Layout => &shown.name,
                Some(_) => return None,
                None => &level.prefix,
            };
            match of_name(name) {
                Some(path) => return Some(path),
                None if named.is_some() => return None,
                None => {}
            }
        }
        None
    }
}
