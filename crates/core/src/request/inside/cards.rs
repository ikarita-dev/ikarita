//! The lines that an open folder does not show at rest (33i): each file
//! keeps each part that it uses and each part that uses it, also a part with
//! no box. The card names them and Impact counts them.

use std::collections::BTreeSet;

use ikarita_model::{Role, StableName};

use super::files::Files;
use super::lines::{Drawn, Lines, add};
use crate::request::LineLook;

impl Files<'_> {
    /// The pairs that `found` does not have.
    pub(super) fn card_lines(&self, drawn: &Drawn, found: &Lines) -> Lines {
        let mut cards = Lines::default();
        for own in self.uses() {
            let pairs: BTreeSet<_> = [true, false]
                .into_iter()
                .filter_map(|is_row| {
                    let end = |at| self.end(at, drawn, is_row);
                    end(own.from).zip(end(own.to))
                })
                .collect();
            for (from, to) in pairs {
                let pair = (from.clone(), to.clone());
                if self.holds_end(from, to) || found.pairs.contains_key(&pair) {
                    continue;
                }
                let look = LineLook {
                    word: None,
                    quiet: true,
                };
                add(&mut cards, pair, own.number, look);
            }
        }
        cards
    }

    /// True when one of the two holds the other one.
    fn holds_end(&self, a: &StableName, b: &StableName) -> bool {
        let is_in = |own: &StableName, holder: &StableName| {
            let at = self.index.find(own);
            at.is_some_and(|at| {
                let mut chain = self.index.chains[at].iter();
                chain.any(|&at| self.index.name(at) == holder)
            })
        };
        is_in(a, b) || is_in(b, a)
    }

    /// The file itself, also when only its folder has a box. A part of the open
    /// folder is its row, or the part directly in the folder that holds it.
    fn end(&self, at: usize, drawn: &Drawn, is_row: bool) -> Option<&StableName> {
        let is_own = self.own.contains(&at);
        if is_own && is_row {
            let near = self.index.chains[at].iter().rev();
            let mut near = near.take_while(|own| self.own.contains(own));
            let closed = near.find_map(|&own| {
                let name = self.index.name(own);
                let is_frame = drawn.get(name)?;
                Some((name, own == at || !is_frame))
            });
            if let Some((name, true)) = closed {
                return Some(name);
            }
        }
        let chain = &self.index.chains[at];
        if is_own {
            let above = chain.iter().position(|&own| own == self.open)?;
            return Some(self.index.name(chain.get(above + 1).copied().unwrap_or(at)));
        }
        if self.part(at).role == Role::Inside {
            let mut apps = chain.iter().filter(|own| !self.index.is_folder(**own));
            let app = apps.find(|own| self.part(**own).role == Role::App);
            if let Some(&app) = app.filter(|app| **app != self.app) {
                return Some(self.index.name(app));
            }
        }
        // A file of a Go package is no part of the map data, so its package has
        // the card. A file with a box keeps the lines of its box.
        if self.is_go() && self.file(at).is_some() && !drawn.contains_key(self.index.name(at)) {
            let mut near = chain.iter().rev();
            let package = near.find(|&&own| self.index.name(own).is_go_package());
            return package.map(|&own| self.index.name(own));
        }
        (!self.index.is_folder(at) && at != self.app).then(|| self.index.name(at))
    }
}
