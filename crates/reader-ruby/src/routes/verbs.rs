//! The calls of one route (27e, "The routes"): `get`, `post`, `patch`,
//! `put`, `delete`, `match`, `root` and `mount`.

use super::scope::Scope;
use super::{Draw, Mount, Route, option, path_text, word, words};
use crate::parse::Arg;
use ikarita_model::HOLE;

/// The method of a verb call.
pub(super) fn verb(method: &str) -> Option<&'static str> {
    Some(match method {
        "get" => "GET",
        "post" => "POST",
        "patch" => "PATCH",
        "put" => "PUT",
        "delete" => "DELETE",
        "match" => "ANY",
        _ => return None,
    })
}

/// The method of a name of `via:`: a verb, `head` or `options`.
fn via_method(name: &str) -> Option<&'static str> {
    match name {
        "head" => Some("HEAD"),
        "options" => Some("OPTIONS"),
        "all" => Some("ANY"),
        _ => verb(name).filter(|method| *method != "ANY"),
    }
}

impl Draw<'_> {
    /// `get`, `post`, `patch`, `put`, `delete` and `match`.
    pub(super) fn verb(
        &mut self,
        source: usize,
        index: usize,
        verb: &'static str,
        args: &[Arg],
        scope: &Scope,
    ) {
        let (path, to) = match args.first() {
            Some(Arg::Pair(key, value)) if !matches!(&**key, Arg::Sym(_)) => {
                (path_text(key), Some(&**value))
            }
            Some(Arg::Pair(..)) | None => return,
            Some(first) => (path_text(first), option(args, "to")),
        };
        let Some((controller, action)) = scope.target(&path, to, args) else {
            return;
        };
        // `post :x, path: "y"`: the action of `x` on the path `y`.
        let written = option(args, "path").map_or(path, path_text);
        let full = scope.route_path(&written, option(args, "on").and_then(word).as_deref());
        let methods: Vec<&'static str> = if verb == "ANY" {
            via(option(args, "via"))
        } else {
            vec![verb]
        };
        let place = self.place(source, index);
        if controller.is_none() && full.contains(HOLE) {
            // No controller to name: only the entry of the path.
            self.not_fixed(&full, &place);
            return;
        }
        for method in methods {
            self.push(Route {
                method,
                path: full.clone(),
                controller: controller.clone(),
                action: action.clone(),
                place: place.clone(),
            });
        }
    }

    /// `root "c#a"`, `root to: "c#a"`.
    pub(super) fn root(&mut self, source: usize, index: usize, args: &[Arg], scope: &Scope) {
        let to = match args.first() {
            Some(first @ Arg::Str(_)) => Some(first),
            _ => option(args, "to"),
        };
        let Some((controller, action)) = scope.target("", to, args) else {
            return;
        };
        let place = self.place(source, index);
        self.push(Route {
            method: "GET",
            path: scope.route_path("", None),
            controller,
            action,
            place,
        });
    }

    /// `mount X => "/p"`, `mount X, at: "/p"`.
    pub(super) fn mount(&mut self, source: usize, index: usize, args: &[Arg], scope: &Scope) {
        let (target, at) = match args.first() {
            Some(Arg::Pair(key, value)) => (&**key, Some(path_text(value))),
            Some(first) => (first, option(args, "at").map(path_text)),
            None => return,
        };
        let Some(at) = at else {
            return;
        };
        let base = scope.route_path(&at, None);
        let path = if base.ends_with('/') {
            format!("{base}*")
        } else {
            format!("{base}/*")
        };
        let place = self.place(source, index);
        self.not_fixed(&path, &place);
        self.out.mounts.push(Mount {
            target: match target {
                Arg::Const(name) => Some(name.clone()),
                _ => None,
            },
            path,
            place,
        });
    }
}

/// The methods of `via:` of `match`: `ANY` for `:all` or none.
fn via(arg: Option<&Arg>) -> Vec<&'static str> {
    let mut methods: Vec<&'static str> = arg
        .map(words)
        .unwrap_or_default()
        .iter()
        .filter_map(|name| via_method(name))
        .collect();
    if methods.is_empty() || methods.contains(&"ANY") {
        methods = vec!["ANY"];
    }
    methods.dedup();
    methods
}
