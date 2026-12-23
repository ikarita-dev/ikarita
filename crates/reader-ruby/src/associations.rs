//! The associations of the models (27e, "The associations"; D417): in a
//! kept file of `app/models/`, each `belongs_to`, `has_one`, `has_many`
//! and `has_and_belongs_to_many` with a symbol names a constant:
//! `class_name:` when it is a fixed text, else the singular of the symbol
//! for `has_many` and `has_and_belongs_to_many`, else the symbol, in
//! camel case. The name resolves as a reference of 27c in the nesting of
//! the call. `polymorphic: true` gives nothing.

use crate::index::Index;
use crate::parse::RbFile;
use crate::paths::{at_or_below, in_folder};
use ikarita_jsonc::inflect::Inflections;

/// One line of an association: the file, its line and the call as
/// written up to the symbol (`belongs_to :customer`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Line<'a> {
    pub to: &'a str,
    pub line: u32,
    pub name: String,
}

/// True for a file of the models of a Rails App folder.
pub(crate) fn is_model(folder: &str, path: &str) -> bool {
    at_or_below(&in_folder(folder, "app/models"), path)
}

/// The lines of the associations of one model file.
pub(crate) fn lines<'a>(file: &RbFile, index: &'a Index, rules: &Inflections) -> Vec<Line<'a>> {
    let mut found = Vec::new();
    for association in &file.associations {
        if association.unknown {
            continue;
        }
        let class = match &association.class_name {
            Some(name) => name.clone(),
            None if association.many => rules.camel(&rules.singular(&association.name)),
            None => rules.camel(&association.name),
        };
        let nesting = &file.nestings[association.nesting as usize];
        if let Some(to) = index.resolve(&class, nesting) {
            found.push(Line {
                to,
                line: association.line,
                name: format!("{} :{}", association.macro_name, association.name),
            });
        }
    }
    found
}
