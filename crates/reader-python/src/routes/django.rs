use std::collections::BTreeSet;

use ikarita_model::Place;

use super::Drawn;
use super::drf::{Routers, draw_router, is_router};
use super::rules::clean;
use super::starts::{included, starts};
use super::views::{View, view};
use crate::entries::{NOT_ON_MAP, entry};
use crate::look::{Look, Object};
use crate::parse::{Call, Expr, HOLE};
use crate::resolve::Spot;

pub(crate) const DJANGO: &str = "django-route";

/// The most lists of routes inside one another.
const DEPTH: usize = 24;

/// The walk of the lists of routes of one App.
pub(super) struct Walk<'l, 'r, 'd> {
    pub look: &'l Look<'r>,
    pub drawn: &'d mut Drawn,
    pub routers: &'l Routers<'r>,
    pub app: usize,
    /// The files and the routers that the walk reached.
    pub seen: BTreeSet<String>,
    /// The files that the walk is in.
    pub stack: Vec<String>,
    pub drawn_routers: BTreeSet<Object>,
}

/// One place of the walk: a file, a line in it, and the start of the path.
#[derive(Clone, Copy)]
pub(super) struct At<'a> {
    pub path: &'a str,
    pub line: u32,
    pub prefix: &'a str,
    left: usize,
}

impl At<'_> {
    pub(super) fn place(&self) -> Place {
        Place::line(self.path, self.line)
    }
}

impl Walk<'_, '_, '_> {
    /// The routes of one file of routes.
    pub(super) fn file(&mut self, path: &str, prefix: &str, left: usize) {
        // A file of routes that includes itself is an error of Django.
        if self.stack.iter().any(|file| file == path) {
            return;
        }
        self.stack.push(path.to_owned());
        self.seen.insert(path.to_owned());
        self.sets(path, prefix, left);
        self.stack.pop();
    }

    fn sets(&mut self, path: &str, prefix: &str, left: usize) {
        let Some(file) = self.look.file(path) else {
            return;
        };
        let own = file.web.sets.iter().filter(|set| set.name == "urlpatterns");
        for set in own {
            let at = At {
                path,
                line: set.line,
                prefix,
                left,
            };
            self.list(at, &set.value);
        }
    }

    fn list(&mut self, at: At<'_>, expr: &Expr) {
        let Some(left) = at.left.checked_sub(1) else {
            return;
        };
        if !self.drawn.budget(self.app, DJANGO).steps(1) {
            return;
        }
        let at = At { left, ..at };
        match expr {
            Expr::List(items) | Expr::Join(items) | Expr::Either(items) => {
                for item in items {
                    self.list(at, item);
                }
            }
            Expr::Star(inner) => self.list(at, inner),
            Expr::Name(name) => {
                if !self.router(at, name) {
                    self.named(at, name);
                }
            }
            Expr::Call(call) => match call.last() {
                "path" | "re_path" | "url" => self.route(at, call),
                "i18n_patterns" => {
                    let prefix = format!("{}<language>/", at.prefix);
                    let at = At {
                        prefix: &prefix,
                        ..at
                    };
                    for item in &call.args {
                        self.list(at, item);
                    }
                }
                "format_suffix_patterns" => {
                    if let Some(inner) = call.args.first() {
                        self.list(at, inner);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    /// The lists with a name; false when no kept file has one.
    fn named(&mut self, at: At<'_>, name: &str) -> bool {
        let Some((to, _, sets)) = self.look.sets(at.path, name) else {
            return false;
        };
        for set in sets {
            let next = At {
                path: &to,
                line: set.line,
                ..at
            };
            self.list(next, &set.value);
        }
        true
    }

    /// `router.urls`; false for each other name.
    fn router(&mut self, at: At<'_>, name: &str) -> bool {
        let Some(object) = name.strip_suffix(".urls") else {
            return false;
        };
        let look = self.look;
        let is = |path: &str, call: &Call| is_router(look, path, call);
        let object = Expr::Name(object.to_owned());
        let found = look.objects(at.path, &object, at.line, &is);
        for router in &found {
            draw_router(self, router, at.prefix);
        }
        !found.is_empty()
    }

    /// One `path(…)`, `re_path(…)` or `url(…)`.
    fn route(&mut self, at: At<'_>, call: &Call) {
        let at = At {
            line: call.line,
            ..at
        };
        let Some(rule) = call.at(0, &["route", "regex"]) else {
            return;
        };
        let rule = self.look.text(at.path, rule, call.line);
        let rule = if call.last() == "path" {
            rule
        } else {
            clean(&rule)
        };
        self.drawn.check(&rule, at.place());
        let whole = format!("{}{rule}", at.prefix);
        if !self.drawn.budget(self.app, DJANGO).bytes(whole.len()) {
            return;
        }
        let at = At {
            prefix: &whole,
            ..at
        };
        let Some(target) = call.at(1, &["view"]) else {
            return;
        };
        match target {
            Expr::Call(inner) if inner.last() == "include" => {
                if let Some(target) = inner.at(0, &["arg"]) {
                    self.include(at, target);
                }
            }
            Expr::List(_) => self.include(at, target),
            Expr::Name(name) if name.ends_with(".urls") => {
                if !self.router(at, name) {
                    self.package(at);
                }
            }
            _ => match view(self.look, at.path, target, call.line) {
                View::Answers(answers) => {
                    let path = format!("/{whole}");
                    for (method, place) in answers {
                        let methods = [method];
                        self.drawn
                            .route(self.app, DJANGO, &methods, &path, &place, None);
                    }
                }
                View::Nothing => {}
                View::Unknown => {
                    let entry = entry(NOT_ON_MAP, Some(at.place()));
                    self.drawn.entries.push(entry);
                }
            },
        }
    }

    fn include(&mut self, at: At<'_>, target: &Expr) {
        let name = match target {
            Expr::Text(name) | Expr::Name(name) => name,
            // `include((patterns, "shop"))`: the patterns, and a name.
            Expr::List(items) => {
                return match items.as_slice() {
                    [first, Expr::Text(_), ..] => self.include(at, first),
                    _ => self.list(at, target),
                };
            }
            Expr::Join(_) | Expr::Either(_) => return self.list(at, target),
            Expr::Call(call)
                if matches!(call.last(), "i18n_patterns" | "format_suffix_patterns") =>
            {
                return self.list(at, target);
            }
            _ => return self.package(at),
        };
        if matches!(target, Expr::Name(_)) && self.router(at, name) {
            return;
        }
        let found = match target {
            Expr::Text(_) => self.look.absolute(at.path, name),
            _ => self.look.find(at.path, name),
        };
        match found {
            Some(Spot { path, name: None }) => {
                if let Some(left) = at.left.checked_sub(1) {
                    self.file(&path, at.prefix, left);
                }
            }
            _ if matches!(target, Expr::Name(_)) && self.named(at, name) => {}
            _ => self.package(at),
        }
    }

    /// The routes of a package, or of a function that makes them: one item for all, when its address has a
    /// start of its own (D671).
    fn package(&mut self, at: At<'_>) {
        if at.prefix.is_empty() || at.prefix == format!("{HOLE}/") {
            self.drawn.package(at.place());
            return;
        }
        let path = format!("/{}*", at.prefix);
        let place = at.place();
        let any = ["ANY".to_owned()];
        self.drawn
            .route(self.app, DJANGO, &any, &path, &place, None);
    }
}

/// The routes of Django and of its REST framework of one App.
pub(crate) fn draw(
    look: &Look<'_>,
    app: usize,
    kept: &[&str],
    routers: &Routers<'_>,
    drawn: &mut Drawn,
) {
    let has_routes = |path: &&&str| {
        let sets = look.file(path).map_or(&[][..], |file| &file.web.sets);
        sets.iter().any(|set| set.name == "urlpatterns")
    };
    let lists: Vec<&str> = kept.iter().filter(has_routes).copied().collect();
    let mut walk = Walk {
        look,
        drawn,
        routers,
        app,
        seen: BTreeSet::new(),
        stack: Vec::new(),
        drawn_routers: BTreeSet::new(),
    };
    for start in starts(look, kept) {
        walk.file(&start, "", DEPTH);
    }
    // A list that no list of the walk includes: its start is not known.
    let rest: Vec<&str> = lists
        .into_iter()
        .filter(|path| !walk.seen.contains(*path))
        .collect();
    let inside: BTreeSet<String> = rest
        .iter()
        .flat_map(|path| {
            let mut list = included(look, path);
            list.retain(|to| to != path);
            list
        })
        .collect();
    let unknown = format!("{HOLE}/");
    for path in rest.iter().filter(|path| !inside.contains(**path)) {
        walk.drawn.check(&unknown, Place::file(path));
        walk.file(path, &unknown, DEPTH);
    }
    for router in routers.of_app(look, app) {
        if !walk.drawn_routers.contains(router) {
            let place = Place::line(&router.path, router.line);
            walk.drawn.check(&unknown, place);
            draw_router(&mut walk, router, &unknown);
        }
    }
}
