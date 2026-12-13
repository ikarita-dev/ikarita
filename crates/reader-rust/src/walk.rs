//! The module tree of one target (04b, "The module tree" and "Test
//! modules"): from its root file, by `mod` items, in source order. Each
//! `mod` item that is a module gives one occurrence; the merge makes the
//! parts. The walk uses a stack of its own, not the recursion of Rust, so
//! a long chain of files cannot overflow the stack of the thread. Each
//! file is walked at most one time in each target.

use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

use ikarita_model::{NotLookedFor, Place, Span, Text};

use crate::code::ScopeCode;
use crate::docs::module_description;
use crate::module_ids::{ModuleIds, ROOT};
use crate::resolve::{FileContext, module_file};
use crate::source::{ModItem, SourceFile, Sources};

/// The entry for a `mod x;` item with no file (04b).
pub(crate) const NO_FILE: &str = "Rust modules with no file";

/// The entry for a second `mod` item that reaches a file that the target
/// already walked (04b).
pub(crate) const SECOND_ITEM: &str = "Rust files that more than one mod item declares";

/// The deepest module that is a part, in levels below the crate (04b).
pub(crate) const MODULE_DEPTH: usize = 64;

/// The entry for a module below the deepest level (04b).
pub(crate) const TOO_DEEP: &str = "Rust modules deeper than 64 levels";

/// One `mod` item that is a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Occurrence {
    /// The number of the module path, from the root of the target.
    pub module: usize,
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

/// One scope of code that the walk visits, with its module path in the
/// target: the code of a file, or of the body of an inline module.
pub(crate) struct Scope {
    /// The number of the module path.
    pub module: usize,
    /// The file that holds the code.
    pub file: String,
    code: Rc<ScopeCode>,
}

impl Scope {
    /// The code of the scope.
    pub(crate) fn code(&self) -> &ScopeCode {
        &self.code
    }
}

/// The folder names of the inline modules around the items of a frame,
/// the innermost first, shared between the frames.
#[derive(Clone, Default)]
struct Inline(Option<Rc<(String, Inline)>>);

impl Inline {
    fn with(&self, name: String) -> Inline {
        Inline(Some(Rc::new((name, self.clone()))))
    }

    /// The names from the outside in.
    fn names(&self) -> Vec<String> {
        let mut names = Vec::new();
        let mut at = self;
        while let Some(link) = &at.0 {
            names.push(link.0.clone());
            at = &link.1;
        }
        names.reverse();
        names
    }
}

/// What the walk of the targets of one crate finds.
pub(crate) struct Walker<'a> {
    files: &'a BTreeSet<String>,
    sources: &'a mut Sources,
    /// The files of the test modules and of the modules inside them.
    pub test_files: BTreeSet<String>,
    /// The walked files that are not test files and have a syntax error.
    pub syntax_errors: BTreeSet<String>,
    pub not_looked_for: Vec<NotLookedFor>,
    /// The scopes of the last target, in the order of the walk; the
    /// caller takes them after each target.
    pub scopes: Vec<Scope>,
    /// The module paths of the crate.
    pub ids: ModuleIds,
}

/// One list of `mod` items to walk: the items of a file, or of the body
/// of an inline module in it, with where the walk is.
struct Frame {
    source: Rc<SourceFile>,
    /// The indexes of the inline modules, from the items of the file down
    /// to the body whose items this frame walks.
    body: Vec<usize>,
    /// The index of the next item of the list.
    next: usize,
    context: Rc<FileContext>,
    /// The folder names of the inline modules around the items.
    inline: Inline,
    /// The number of the module path of the items.
    module: usize,
    /// The level of that module below the crate (0 for the crate).
    depth: usize,
    /// True below the deepest level: the modules are no parts, and their
    /// code counts for the module at the deepest level.
    deep: bool,
    /// True inside a test module: no occurrence, only test files.
    test: bool,
    /// True for the frame of a file: its end removes the file from the
    /// chain.
    file: bool,
}

/// The items of the list at the indexes `body` of the file.
fn list<'s>(source: &'s SourceFile, body: &[usize]) -> &'s [ModItem] {
    let mut items = source.items.as_slice();
    for &at in body {
        items = items
            .get(at)
            .and_then(|item| item.body.as_ref())
            .map_or(&[], |body| body.items.as_slice());
    }
    items
}

impl<'a> Walker<'a> {
    pub(crate) fn new(files: &'a BTreeSet<String>, sources: &'a mut Sources) -> Self {
        Walker {
            files,
            sources,
            test_files: BTreeSet::new(),
            syntax_errors: BTreeSet::new(),
            not_looked_for: Vec::new(),
            scopes: Vec::new(),
            ids: ModuleIds::default(),
        }
    }

    fn scope(&mut self, module: usize, file: &str, code: &Rc<ScopeCode>) {
        self.scopes.push(Scope {
            module,
            file: file.to_owned(),
            code: Rc::clone(code),
        });
    }

    /// The occurrences of the target with this root file, in the order of
    /// the steps of 04b.
    pub(crate) fn target(&mut self, root: &str) -> Vec<Occurrence> {
        let source = self.sources.get(root);
        if source.syntax_error {
            self.syntax_errors.insert(root.to_owned());
        }
        self.scope(ROOT, root, &source.code);
        let mut walked: HashSet<String> = HashSet::from([root.to_owned()]);
        let mut chain: Vec<String> = vec![root.to_owned()];
        let mut stack = vec![Frame {
            source,
            body: Vec::new(),
            next: 0,
            context: Rc::new(FileContext::root(root)),
            inline: Inline::default(),
            module: ROOT,
            depth: 0,
            deep: false,
            test: false,
            file: true,
        }];
        let mut found = Vec::new();
        while let Some(frame) = stack.last_mut() {
            let at = frame.next;
            frame.next += 1;
            let source = Rc::clone(&frame.source);
            let Some(item) = list(&source, &frame.body).get(at) else {
                if stack.pop().is_some_and(|done| done.file) {
                    chain.pop();
                }
                continue;
            };
            let next = self.item(item, frame, at, &mut walked, &mut chain, &mut found);
            stack.extend(next);
        }
        found
    }

    /// Walks one item of the frame, and gives the frame of its items, if
    /// they are walked.
    fn item(
        &mut self,
        item: &ModItem,
        frame: &Frame,
        at: usize,
        walked: &mut HashSet<String>,
        chain: &mut Vec<String>,
        found: &mut Vec<Occurrence>,
    ) -> Option<Frame> {
        let test_module = item.attrs.test_module;
        if !frame.test && !test_module && item.attrs.test_item {
            return None;
        }
        let test = frame.test || test_module;
        // A module below the deepest level is not a part: its code counts
        // for the module at the deepest level.
        let deep = frame.deep || frame.depth >= MODULE_DEPTH;
        if deep && !frame.deep && !test {
            self.entry(TOO_DEEP, &frame.context.path, item.mod_line);
        }
        let (module, depth) = if deep {
            (frame.module, frame.depth)
        } else {
            (self.ids.child(frame.module, &item.name), frame.depth + 1)
        };
        let part = !test && !deep;
        let path_attribute = item.attrs.path.clone();
        let holder = frame.context.path.clone();
        if let Some(body) = &item.body {
            if part {
                found.push(Occurrence {
                    module,
                    code: Place::line(&holder, item.mod_line),
                    span: Some(Span {
                        path: holder.clone(),
                        first_line: item.first_line,
                        last_line: body.last_line,
                    }),
                    file: None,
                    description: module_description(
                        (&holder, &item.inner_docs),
                        (&holder, &item.outer_docs),
                    ),
                    holder,
                    folder: None,
                });
            }
            let mut inside = frame.body.clone();
            inside.push(at);
            if !test {
                self.scope(module, &frame.context.path, &body.code);
            }
            let inline = frame
                .inline
                .with(path_attribute.unwrap_or_else(|| item.name.clone()));
            return Some(Frame {
                source: Rc::clone(&frame.source),
                body: inside,
                next: 0,
                context: Rc::clone(&frame.context),
                inline,
                module,
                depth,
                deep,
                test,
                file: false,
            });
        }
        let file = module_file(
            &frame.context,
            &frame.inline.names(),
            &item.name,
            path_attribute.as_deref(),
            self.files,
        );
        let Some(file) = file else {
            if part {
                self.entry(NO_FILE, &holder, item.mod_line);
            }
            return None;
        };
        let context = FileContext::module(&file, path_attribute.is_some());
        let source = self.sources.get(&file);
        if test {
            self.test_files.insert(file.clone());
        } else if part {
            let description = if source.syntax_error {
                None
            } else {
                module_description((&file, &source.inner_docs), (&holder, &item.outer_docs))
            };
            found.push(Occurrence {
                module,
                code: Place::file(&file),
                span: None,
                file: Some(file.clone()),
                holder: holder.clone(),
                folder: path_attribute
                    .is_none()
                    .then(|| context.module_folder.clone()),
                description,
            });
        }
        // A loop by `#[path]`: a file on the chain is not followed.
        if chain.contains(&file) {
            return None;
        }
        // A file that this target already walked is not walked again.
        if !walked.insert(file.clone()) {
            if part {
                self.entry(SECOND_ITEM, &holder, item.mod_line);
            }
            return None;
        }
        if source.syntax_error && !test {
            self.syntax_errors.insert(file.clone());
        }
        if !test {
            self.scope(module, &file, &source.code);
        }
        chain.push(file);
        Some(Frame {
            source,
            body: Vec::new(),
            next: 0,
            context: Rc::new(context),
            inline: Inline::default(),
            module,
            depth,
            deep,
            test,
            file: true,
        })
    }

    fn entry(&mut self, text: &str, path: &str, line: u32) {
        self.not_looked_for.push(NotLookedFor {
            text: text.to_owned(),
            place: Some(Place::line(path, line)),
        });
    }
}

#[cfg(test)]
mod deep_tests;
#[cfg(test)]
mod tests;
