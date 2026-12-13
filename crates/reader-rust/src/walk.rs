//! The module tree of one target (04b, "The module tree" and "Test
//! modules"): from its root file, by `mod` items, in source order. Each
//! `mod` item that is a module gives one occurrence; the merge makes the
//! parts.

use std::collections::BTreeSet;

use ikarita_model::{NotLookedFor, Place, Span, Text};

use crate::docs::module_description;
use crate::resolve::{FileContext, module_file};
use crate::source::{ModItem, Sources};

/// The entry for a `mod x;` item with no file (04b).
pub(crate) const NO_FILE: &str = "Rust modules with no file";

/// One `mod` item that is a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Occurrence {
    /// The module path, from the root of the target.
    pub path: Vec<String>,
    pub code: Place,
    /// The lines of a module written inside a file.
    pub span: Option<Span>,
    /// The file of a module in its own file.
    pub file: Option<String>,
    /// The file that holds the `mod` item.
    pub holder: String,
    /// The module folder of the file; `None` for a module written inside a
    /// file, or a file that a `#[path]` attribute gave.
    pub folder: Option<String>,
    pub description: Option<Text>,
}

/// What the walk of the targets of one crate finds.
pub(crate) struct Walker<'a> {
    files: &'a BTreeSet<String>,
    sources: &'a mut Sources,
    /// The files of the test modules and of the modules inside them.
    pub test_files: BTreeSet<String>,
    pub not_looked_for: Vec<NotLookedFor>,
}

/// Where the walk is: the file, the inline modules around the items in
/// it, and the module path of the items.
struct At<'a> {
    context: &'a FileContext,
    inline: Vec<String>,
    path: Vec<String>,
    /// True inside a test module: no occurrence, only test files.
    test: bool,
}

impl<'a> Walker<'a> {
    pub(crate) fn new(files: &'a BTreeSet<String>, sources: &'a mut Sources) -> Self {
        Walker {
            files,
            sources,
            test_files: BTreeSet::new(),
            not_looked_for: Vec::new(),
        }
    }

    /// The occurrences of the target with this root file, in the order of
    /// the steps of 04b.
    pub(crate) fn target(&mut self, root: &str) -> Vec<Occurrence> {
        let source = self.sources.get(root);
        let context = FileContext::root(root);
        let at = At {
            context: &context,
            inline: Vec::new(),
            path: Vec::new(),
            test: false,
        };
        let mut found = Vec::new();
        let mut chain = vec![root.to_owned()];
        self.items(&source.items, &at, &mut chain, &mut found);
        found
    }

    fn items(
        &mut self,
        items: &[ModItem],
        at: &At,
        chain: &mut Vec<String>,
        found: &mut Vec<Occurrence>,
    ) {
        for item in items {
            let test_module = item.attrs.test_module;
            if !at.test && !test_module && item.attrs.test_item {
                continue;
            }
            let test = at.test || test_module;
            let mut path = at.path.clone();
            path.push(item.name.clone());
            let path_attribute = item.attrs.path.clone();
            if let Some(body) = &item.body {
                if !test {
                    let holder = at.context.path.clone();
                    let description = module_description(
                        (&holder, &item.inner_docs),
                        (&holder, &item.outer_docs),
                    );
                    found.push(Occurrence {
                        path: path.clone(),
                        code: Place::line(&holder, item.mod_line),
                        span: Some(Span {
                            path: holder.clone(),
                            first_line: item.first_line,
                            last_line: body.last_line,
                        }),
                        file: None,
                        holder,
                        folder: None,
                        description,
                    });
                }
                let mut inline = at.inline.clone();
                inline.push(path_attribute.unwrap_or_else(|| item.name.clone()));
                let inside = At {
                    context: at.context,
                    inline,
                    path,
                    test,
                };
                self.items(&body.items, &inside, chain, found);
                continue;
            }
            let file = module_file(
                at.context,
                &at.inline,
                &item.name,
                path_attribute.as_deref(),
                self.files,
            );
            let Some(file) = file else {
                if !test {
                    self.not_looked_for.push(NotLookedFor {
                        text: NO_FILE.to_owned(),
                        place: Some(Place::line(&at.context.path, item.mod_line)),
                    });
                }
                continue;
            };
            let context = FileContext::module(&file, path_attribute.is_some());
            let source = self.sources.get(&file);
            if test {
                self.test_files.insert(file.clone());
            } else {
                let description = if source.syntax_error {
                    None
                } else {
                    module_description(
                        (&file, &source.inner_docs),
                        (&at.context.path, &item.outer_docs),
                    )
                };
                found.push(Occurrence {
                    path: path.clone(),
                    code: Place::file(&file),
                    span: None,
                    file: Some(file.clone()),
                    holder: at.context.path.clone(),
                    folder: path_attribute
                        .is_none()
                        .then(|| context.module_folder.clone()),
                    description,
                });
            }
            // A loop by `#[path]`: a file on the chain is not followed.
            if chain.contains(&file) {
                continue;
            }
            chain.push(file);
            let inside = At {
                context: &context,
                inline: Vec::new(),
                path,
                test,
            };
            self.items(&source.items, &inside, chain, found);
            chain.pop();
        }
    }
}

#[cfg(test)]
mod tests;
