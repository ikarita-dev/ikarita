//! The levels and the count of the guard (see the guard).

use std::cell::Cell;
use std::iter::Peekable;
use std::rc::Rc;

use proc_macro2::{Delimiter, Group, TokenTree};

use super::items::ItemLevel;

/// The kind of a mark: a `<` or a `|` that can open a list whose `,` does
/// not end the forms before it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Angle,
    Pipe,
}

/// What the last token of a level was: it tells what a `|` after it is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Last {
    /// The start of the group: a `|` here opens a closure or a pattern.
    Start,
    /// An identifier that is not a keyword: it ends an operand, and a `!`
    /// after it is a macro.
    Ident,
    /// The end of an operand: a literal, `self`, `true`, …, a `(…)` or a
    /// `[…]` group.
    Operand,
    /// A token after which an operand starts: an operator, `,`, `;`, `=`,
    /// `=>`, or a word such as `return` or `move`.
    Prefix,
    /// A `#`, or `#!`, of an attribute.
    Hash,
    /// Each other token: a `|` after it can be anything.
    Other,
}

/// The tokens of one level.
pub(super) type Tokens<'a> = Peekable<Box<dyn Iterator<Item = TokenTree> + 'a>>;

/// The tokens of one group, its count, its marks and its last token.
pub(super) struct Level<'a> {
    pub tokens: Tokens<'a>,
    delimiter: Delimiter,
    /// The forms that are open in the group: it only grows, except at a
    /// point where `syn` is back at the base of the group or of a list.
    count: usize,
    /// Each `<` and `|` that can still be open, with the count after it.
    marks: Vec<(Mark, usize)>,
    pub last: Last,
    /// After `#`: the last token before it, for the end of the attribute.
    pub hash: Option<Last>,
    /// While the parameters of a closure are open: the place of the mark
    /// of their first `|`.
    params: Option<usize>,
    /// After a `|` that can be anything: up to the `;`, a `|` after an
    /// operand can end the parameters of a closure too.
    unsure: bool,
    /// For the group of an attribute: the last token of the level around it.
    restore: Option<Last>,
    /// Inside a `use` item, up to its `;`: each `::` adds 1, because `syn`
    /// parses a use tree by recursion (`UseTree::parse`).
    pub in_use: bool,
    /// True when the last token was `use` or a `::` of a `use` item: a
    /// `{}` group here is a group of the use tree.
    pub tree_next: bool,
    /// True for a `{}` group of a use tree.
    use_tree: bool,
    /// True when the last token was a `!` that can end the path of a
    /// macro call: a `{}` group here is the body of the macro.
    pub bang_next: bool,
    /// True for the `{}` body of a macro call (see `items`).
    macro_body: bool,
    /// The items of the level (see `items`).
    pub item: ItemLevel,
}

/// The state of the guard.
pub(super) struct Guard<'a> {
    pub levels: Vec<Level<'a>>,
    /// The sum over the levels of 1 and their count.
    pub depth: usize,
    /// The count of the tokens read, at each level, groups included.
    pub count: Rc<Cell<usize>>,
}

impl<'a> Guard<'a> {
    /// The guard of the tokens of a file.
    pub(super) fn new(tokens: Box<dyn Iterator<Item = TokenTree> + 'a>) -> Self {
        let mut guard = Guard {
            levels: Vec::new(),
            depth: 0,
            count: Rc::default(),
        };
        guard.push_level(tokens, Delimiter::None, None, false, true);
        guard
    }

    fn push_level(
        &mut self,
        tokens: Box<dyn Iterator<Item = TokenTree> + 'a>,
        delimiter: Delimiter,
        restore: Option<Last>,
        use_tree: bool,
        items: bool,
    ) {
        // Each token counts when it is read, also the joined punctuation
        // and the parts of a lifetime that the rules read.
        let count = Rc::clone(&self.count);
        let counted = tokens.inspect(move |_| count.set(count.get() + 1));
        let tokens: Box<dyn Iterator<Item = TokenTree> + 'a> = Box::new(counted);
        self.levels.push(Level {
            tokens: tokens.peekable(),
            delimiter,
            count: 0,
            marks: Vec::new(),
            last: Last::Start,
            hash: None,
            params: None,
            unsure: false,
            restore,
            in_use: use_tree,
            tree_next: false,
            use_tree,
            bang_next: false,
            macro_body: false,
            item: ItemLevel::new(items),
        });
        self.depth += 1;
    }

    pub(super) fn level(&mut self) -> Option<&mut Level<'a>> {
        self.levels.last_mut()
    }

    pub(super) fn last(&self) -> Last {
        self.levels.last().map_or(Last::Other, |level| level.last)
    }

    pub(super) fn set_last(&mut self, last: Last) {
        if let Some(level) = self.level() {
            level.last = last;
        }
    }

    /// A group token: its tokens are read next. The group of an attribute
    /// gives back the last token before the `#`. A `{}` group after `use`
    /// or after a `::` of a `use` item is a group of the use tree. A `{}`
    /// group right after the `!` of a macro call is the body of the macro:
    /// it opens no item level and ends no item (see `items`).
    pub(super) fn open_group(&mut self, group: Group, tree_next: bool, bang_next: bool) {
        let restore = self.level().and_then(|level| {
            let hash = level.hash.take();
            hash.filter(|_| level.last == Last::Hash && group.delimiter() == Delimiter::Bracket)
        });
        let delimiter = group.delimiter();
        let use_tree = tree_next && delimiter == Delimiter::Brace;
        let macro_body = bang_next && delimiter == Delimiter::Brace;
        let items = delimiter == Delimiter::Brace
            && !use_tree
            && !macro_body
            && self
                .level()
                .is_some_and(|level| level.item.opens_items() && !level.angle_open());
        self.push_level(
            Box::new(group.stream().into_iter()),
            delimiter,
            restore,
            use_tree,
            items,
        );
        if let Some(level) = self.level() {
            level.macro_body = macro_body;
        }
    }

    /// The end of the tokens of a group: its count ends with it, because
    /// the recursion of `syn` inside a group ends at its end.
    pub(super) fn end_group(&mut self) {
        if let Some(level) = self.levels.pop() {
            self.depth -= 1 + level.count;
            // A `{}` body that is not a group of the use tree ends a `use`
            // of the level around it (`impl Sized + use<'a> { … }`).
            if level.delimiter == Delimiter::Brace
                && !level.use_tree
                && let Some(outer) = self.levels.last_mut()
            {
                outer.in_use = false;
            }
            // At an item level, a `{}` group with no `<` open and no `=`
            // before it ends an item: `syn` is back at its loop of items.
            // The body of a macro call does not: in a header it is a type
            // (`fn f() -> m!{} where … { … }`).
            if level.delimiter == Delimiter::Brace
                && !level.macro_body
                && let Some(outer) = self.levels.last()
                && outer.item.ends_item()
                && !outer.angle_open()
            {
                self.reset();
            }
            let last = match (level.restore, level.delimiter) {
                (Some(last), _) => last,
                (None, Delimiter::Parenthesis | Delimiter::Bracket) => Last::Operand,
                // After `{…}` a statement can start: `if a {} |x, y| x;`.
                (None, _) => Last::Other,
            };
            self.set_last(last);
        }
    }

    /// One more open form.
    pub(super) fn add(&mut self, forms: usize) {
        if let Some(level) = self.level() {
            level.count += forms;
            self.depth += forms;
        }
    }

    /// A mark at a `<` or a `|`, with the count after it.
    pub(super) fn mark(&mut self, mark: Mark) {
        if let Some(level) = self.level() {
            let count = level.count;
            level.marks.push((mark, count));
        }
    }

    /// Removes the last mark when it is of this kind.
    pub(super) fn unmark(&mut self, mark: Mark) -> bool {
        let Some(level) = self.level() else {
            return false;
        };
        if level.marks.last().is_some_and(|(kind, _)| *kind == mark) {
            level.marks.pop();
            return true;
        }
        false
    }

    /// `,`: `syn` is back in the list of the last open `<` or `|`, or else
    /// at the base of the group.
    pub(super) fn comma(&mut self) {
        if let Some(level) = self.levels.last_mut() {
            let to = level.marks.last().map_or(0, |(_, count)| *count);
            let lower = level.count.saturating_sub(to);
            level.count -= lower;
            self.depth -= lower;
        }
    }

    /// `;`: `syn` is back at the base of the group.
    pub(super) fn reset(&mut self) {
        if let Some(level) = self.levels.last_mut() {
            self.depth -= level.count;
            level.count = 0;
            level.marks.clear();
            level.params = None;
            level.unsure = false;
            level.in_use = false;
            level.item.reset();
        }
    }

    /// True after a `|` that can be anything, up to the `;`.
    pub(super) fn unsure(&self) -> bool {
        self.levels.last().is_some_and(|level| level.unsure)
    }

    /// A `|` that can be anything: one form, and a mark that stays.
    pub(super) fn unsure_pipe(&mut self) {
        self.add(1);
        self.mark(Mark::Pipe);
        if let Some(level) = self.level() {
            level.unsure = true;
        }
    }

    /// True while the parameters of a closure are open.
    pub(super) fn in_params(&self) -> bool {
        self.levels
            .last()
            .is_some_and(|level| level.params.is_some())
    }

    /// The first `|` of the parameters of a closure: one form for the
    /// body, and a mark for the `,` of the parameters.
    pub(super) fn open_params(&mut self) {
        self.add(1);
        self.mark(Mark::Pipe);
        if let Some(level) = self.level() {
            level.params = Some(level.marks.len() - 1);
        }
    }

    /// The `|` that ends the parameters (`expr_closure` of `syn`: they
    /// end at the next `|`, because a parameter is `Pat::parse_single`
    /// and a type, which have no `|` outside a group). The body stays
    /// counted; a `,` after it ends the closure, so the mark goes. It adds
    /// one form: a state of parameters that is wrong can then never hide
    /// the start of a closure for nothing.
    pub(super) fn close_params(&mut self) {
        if let Some(level) = self.level()
            && let Some(at) = level.params.take()
        {
            level.marks.truncate(at);
        }
        self.add(1);
    }

    /// A token that cannot be in the parameters of a closure (`=>`, `if`,
    /// `in`, a `=` outside a `<…>`): the first `|` was the leading `|` of
    /// a pattern (`Pat::parse_multi_with_leading_vert` of `syn`), which
    /// opens no form that the `,` must keep.
    pub(super) fn end_leading_vert(&mut self, only_on_top: bool) {
        if let Some(level) = self.level()
            && let Some(at) = level.params
            && (!only_on_top || level.marks.len() == at + 1)
        {
            level.marks.truncate(at);
            level.params = None;
        }
    }
}

impl Level<'_> {
    /// True when a `<` of the level is still open.
    pub(super) fn angle_open(&self) -> bool {
        self.marks.iter().any(|(mark, _)| *mark == Mark::Angle)
    }
}
