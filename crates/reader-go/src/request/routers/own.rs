//! A router type that the App makes itself around the router of a library
//! (33e, "The limits"): the reader sees its routes and does not read them.

use super::{Routers, router};
use crate::request::index::Item;
use crate::request::outline::{Call, TypeKind};
use crate::request::texts::is_fixed;
use crate::request::words::verb;

impl Routers<'_, '_, '_> {
    /// `m.Get("/home", home)`, where the type of `m` holds a chi router: the
    /// file has a route that the map does not show.
    pub(super) fn own_router(&mut self, function: usize, call: &Call, method: usize) {
        let index = self.values.index;
        let source = &index.functions[method];
        let is_route = verb(&source.item.name).is_some() && call.args.len() > 1;
        let (Some(owner), true) = (&source.item.owner, is_route) else {
            return;
        };
        let Some(path) = call.args[0].map(|at| self.values.text(function, at)) else {
            return;
        };
        if !is_fixed(&path) || !(path.is_empty() || path.starts_with('/')) {
            return;
        }
        let package = index.files[source.file].package;
        let Some(Item::Type(ty)) = index.item(package, owner) else {
            return;
        };
        let ty = &index.types[ty];
        let TypeKind::Struct(fields) = &ty.item.kind else {
            return;
        };
        let mut fields = fields.iter().filter_map(|own| index.ty(&own.1, ty.file));
        if fields.any(|own| router(&own).is_some()) {
            self.unread.insert(index.functions[function].file);
        }
    }
}
