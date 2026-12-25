//! What the TypeScript and JavaScript reader did not look for (19a, "The
//! entries of what the map did not look for"; D46): the texts, and the
//! entries of the imports that give no relation.

use std::collections::BTreeMap;

use ikarita_model::{NotLookedFor, Place};

use crate::resolve::Target;

pub(crate) const NOT_HELD: &str = "imports of a file that the repository does not hold";
pub(crate) const LEFT_OUT: &str = "imports of a file that the map leaves out";
pub(crate) const UNDECLARED: &str = "imports of a name that no package.json declares";
pub(crate) const TWIN: &str = "imports of a package name that two packages of the repository have";
pub(crate) const LEAVES: &str = "imports that leave the repository";
pub(crate) const DYNAMIC: &str = "imports whose module is not a fixed text";
pub(crate) const LOADS: &str = "files that JavaScript loads with new URL or import.meta.glob";
pub(crate) const UNREAD_SCRIPT: &str =
    "scripts of component files in a language that the map cannot read";
pub(crate) const TEMPLATE_NAMES: &str = "components that a template uses with no import line";
pub(crate) const AUTO_IMPORTS: &str =
    "components and functions that the framework imports with no import line";
pub(crate) const LOOSE: &str = "JavaScript and TypeScript files outside a package and a website";
pub(crate) const PARTIAL: &str = "JavaScript and TypeScript files that the map reads only in part";
pub(crate) const OVER_IMPORTS: &str =
    "JavaScript and TypeScript files with imports over the limit of the map";
pub(crate) const UNREADABLE: &str = "configuration files of JavaScript that cannot be read";
pub(crate) const OVER_FILES: &str = "code files over the limit of the map";
pub(crate) const REFUSED: &str = "files too large or too deeply nested to read";
pub(crate) const NO_ENGINE: &str = "database packages that do not name their engine";
pub(crate) const PRISMA: &str = "Prisma schemas with no single provider";
pub(crate) const ENV_DYNAMIC: &str = "environment variables with a name that is not a fixed text";
pub(crate) const VERCEL: &str = "vercel.json files that cannot be read";
pub(crate) const NO_CODE: &str = "jobs whose code is not on the map";
pub(crate) const NO_METHODS: &str = "route files whose methods the map cannot read";
pub(crate) const NEXT_CALLS: &str = "calls to a route of a Next.js app with a variable in place of a fixed word, or with an address from a property, an object or a function";

/// Each fixed text of `notLookedFor` that the reader gives (09c): a test
/// checks that each one is safe as markdown.
#[must_use]
pub fn not_looked_for_texts() -> Vec<String> {
    [
        NOT_HELD,
        LEFT_OUT,
        UNDECLARED,
        TWIN,
        LEAVES,
        DYNAMIC,
        LOADS,
        UNREAD_SCRIPT,
        TEMPLATE_NAMES,
        AUTO_IMPORTS,
        LOOSE,
        PARTIAL,
        OVER_IMPORTS,
        UNREADABLE,
        OVER_FILES,
        REFUSED,
        NO_ENGINE,
        PRISMA,
        ENV_DYNAMIC,
        VERCEL,
        NO_CODE,
        NO_METHODS,
        NEXT_CALLS,
        ikarita_model::HOST_NOT_FIXED,
        ikarita_model::FOLDER_NOT_FIXED,
    ]
    .map(str::to_owned)
    .to_vec()
}

/// The entries of the imports of the kept files: one for each import,
/// but one for each undeclared name, at its first place.
#[derive(Default)]
pub(crate) struct ImportEntries {
    pub list: Vec<NotLookedFor>,
    undeclared: BTreeMap<String, Place>,
}

impl ImportEntries {
    /// The entry of one import, when its target gives one. `left_out` is
    /// true for a code file that the map leaves out and that is not a file
    /// of types only.
    pub(crate) fn add(&mut self, target: &Target, place: Place, left_out: bool) {
        let text = match target {
            Target::File(_) if left_out => LEFT_OUT,
            Target::NotHeld => NOT_HELD,
            Target::Leaves => LEAVES,
            Target::Twin => TWIN,
            Target::Undeclared(name) => {
                let first = self
                    .undeclared
                    .entry(name.clone())
                    .or_insert_with(|| place.clone());
                if place < *first {
                    *first = place;
                }
                return;
            }
            _ => return,
        };
        self.list.push(entry(text, Some(place)));
    }

    /// The entries, with one for each undeclared name.
    pub(crate) fn finish(mut self) -> Vec<NotLookedFor> {
        self.list.extend(
            self.undeclared
                .into_values()
                .map(|place| entry(UNDECLARED, Some(place))),
        );
        self.list
    }
}

/// One entry.
pub(crate) fn entry(text: &str, place: Option<Place>) -> NotLookedFor {
    NotLookedFor {
        text: text.to_owned(),
        place,
    }
}
