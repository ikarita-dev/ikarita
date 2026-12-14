//! The end of an item in the guard (04b, "A file over a limit of
//! depth"): at an item level, the count goes back to 0 when a `{}` group
//! ends an item, because `syn` parses the items of a level in a loop
//! (`File::parse`, `ItemImpl::parse`, …) and is back at that loop after
//! the item.
//!
//! An **item level** is the file, and the body of an item whose header
//! has `impl`, `trait`, `mod` or `extern` and none of `fn`, `struct`,
//! `enum` and `union`. A block (the body of a function, a closure, a
//! `match`) is never an item level: there a `{}` group can be followed by
//! more of an expression (`|| {a} + b`, `-{a}.f(…)`).
//!
//! At an item level, a `{}` group ends an item when no `<` is open (a
//! `{}` group inside `<…>` is a const argument of the header:
//! `impl A<{1}> for B {}`) and no `=` was read outside a `<…>` since the
//! last reset (after `=`, an expression of a `const`, a `static` or a
//! `type` can go on after a `{}` group). A `=` inside `<…>` binds a type
//! or gives a default (`Iterator<Item = u8>`); it opens no expression of
//! the item.
//!
//! A `{}` group right after a `!` that can end the path of a macro call
//! (a `!` that does not follow `->`, an operator, `,`, `=` or another
//! token after which an operand starts) is the body of the macro: it
//! ends no item and opens no item level, and the words of the item stay.
//! In `syn` 3.0.10, the only `{}` group of a header of an item outside
//! `<…>`, `()` and `[]` is the body of a type macro (`ty::ambig_ty`:
//! `fn f() -> m!{} where impl A: B { … }`, `where m!{}: A`, `impl m!{}
//! for X`): bounds, generics, where clauses, an ABI and a visibility
//! have none. A `!` after `->` is the never type, so the body of
//! `fn f() -> ! { … }` still ends its item. A macro call with braces at
//! an item level (`m! { … }`) is an item that resets nothing; nothing
//! adds up after it.

use super::frames::Guard;

/// What the guard knows about the items of one level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ItemLevel {
    /// True for an item level.
    pub items: bool,
    /// A `=` outside a `<…>` since the last reset.
    pub equals: bool,
    /// `impl`, `trait`, `mod` or `extern` since the last reset.
    pub container: bool,
    /// `fn`, `struct`, `enum` or `union` since the last reset.
    pub other: bool,
}

impl ItemLevel {
    /// The state of a level: an item level, or not.
    pub(super) fn new(items: bool) -> Self {
        ItemLevel {
            items,
            ..ItemLevel::default()
        }
    }

    /// The state after a reset of the level: only its kind stays.
    pub(super) fn reset(&mut self) {
        *self = ItemLevel::new(self.items);
    }

    /// A word of the level.
    pub(super) fn word(&mut self, word: &str) {
        match word {
            "impl" | "trait" | "mod" | "extern" => self.container = true,
            "fn" | "struct" | "enum" | "union" => self.other = true,
            _ => {}
        }
    }

    /// True when a `{}` group that starts here is the body of an item
    /// whose items are an item level, given that no `<` is open (a `{}`
    /// group inside `<…>` is a const argument: `impl A<{ … }> for B`).
    pub(super) fn opens_items(&self) -> bool {
        self.items && self.container && !self.other && !self.equals
    }

    /// True when a `{}` group that ends here ends an item, given that no
    /// `<` is open.
    pub(super) fn ends_item(&self) -> bool {
        self.items && !self.equals
    }
}

/// The rules of `use` items (see the guard) and of the ends of items.
impl Guard<'_> {
    /// Takes the mark of a token after `use` or after a `::` of a `use`
    /// item: it holds only for the next token.
    pub(super) fn take_tree_next(&mut self) -> bool {
        self.level()
            .is_some_and(|level| std::mem::take(&mut level.tree_next))
    }

    /// Takes the mark of a token after a `!` that can end the path of a
    /// macro call: it holds only for the next token.
    pub(super) fn take_bang_next(&mut self) -> bool {
        self.level()
            .is_some_and(|level| std::mem::take(&mut level.bang_next))
    }

    /// A `!`. After a token that an operand follows (`->`, `&`, `,`, …)
    /// it is the never type or a `!` of an expression; after any other
    /// token it can end the path of a macro call (`m!`, `a::m!`,
    /// `self!`, `gen!`, and also `impl !`, which is no macro: the rule may
    /// take too much for a macro, never too little).
    pub(super) fn bang(&mut self, after_prefix: bool) {
        if let Some(level) = self.level() {
            level.bang_next = !after_prefix;
        }
    }

    /// The word `use`: a `use` item starts, up to its `;`.
    pub(super) fn start_use(&mut self) {
        if let Some(level) = self.level() {
            level.in_use = true;
            level.tree_next = true;
        }
    }

    /// A `::`: inside a `use` item, one more form.
    pub(super) fn path_separator(&mut self) {
        let in_use = self.level().is_some_and(|level| level.in_use);
        if in_use {
            self.add(1);
            if let Some(level) = self.level() {
                level.tree_next = true;
            }
        }
    }

    /// A word of the level, for the items (see `items`).
    pub(super) fn item_word(&mut self, word: &str) {
        if let Some(level) = self.level() {
            level.item.word(word);
        }
    }

    /// A `=`: outside a `<…>`, it can start an expression of the item.
    pub(super) fn equals(&mut self) {
        if let Some(level) = self.level()
            && !level.angle_open()
        {
            level.item.equals = true;
        }
    }
}
