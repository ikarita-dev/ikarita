//! The frames and the open forms of the guard (see the guard).

use std::cell::Cell;
use std::iter::Peekable;
use std::rc::Rc;

use proc_macro2::{Delimiter, Group, TokenTree};

/// The kind of a frame.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Group,
    Angle,
    /// The `<…>` of binders after `for` or `impl`: its end is no operand.
    Binder,
    Pipe,
}

/// One frame, with its open forms.
struct Frame {
    kind: Kind,
    prefix: usize,
    tail: usize,
}

impl Frame {
    fn new(kind: Kind) -> Self {
        Frame {
            kind,
            prefix: 0,
            tail: 0,
        }
    }

    fn weight(&self) -> usize {
        1 + self.prefix + self.tail
    }
}

/// What the last token of a group was.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Last {
    Operand,
    /// The `>` that closed a `<…>`: an operand, but a word after it does
    /// not start a statement, because the `<` can be a comparison.
    Closed,
    Literal,
    /// The word `else`.
    Else,
    /// A prefix `&` or `&&`.
    Amp,
    /// The word `for` or `impl`.
    Binder,
    Other,
}

/// The tokens of one level.
pub(super) type Tokens<'a> = Peekable<Box<dyn Iterator<Item = TokenTree> + 'a>>;

/// The tokens of one group, its frames (the first is the group) and its
/// last token.
pub(super) struct Level<'a> {
    pub tokens: Tokens<'a>,
    frames: Vec<Frame>,
    last: Last,
    /// After `#` or `#!`: the last token before it. The bracket group of
    /// an attribute does not change the last token.
    pub attribute: Option<Last>,
    /// For the group of an attribute: the last token of the group around it.
    restore: Option<Last>,
}

/// The state of the guard.
pub(super) struct Guard<'a> {
    pub levels: Vec<Level<'a>>,
    /// The sum of the weights of the open frames.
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
        guard.push_level(tokens, None);
        guard
    }

    fn push_level(
        &mut self,
        tokens: Box<dyn Iterator<Item = TokenTree> + 'a>,
        restore: Option<Last>,
    ) {
        // Each token counts when it is read, also the joined punctuation
        // and the parts of a lifetime that the rules read.
        let count = Rc::clone(&self.count);
        let counted = tokens.inspect(move |_| count.set(count.get() + 1));
        let tokens: Box<dyn Iterator<Item = TokenTree> + 'a> = Box::new(counted);
        self.levels.push(Level {
            tokens: tokens.peekable(),
            frames: vec![Frame::new(Kind::Group)],
            last: Last::Other,
            attribute: None,
            restore,
        });
        self.depth += 1;
    }

    pub(super) fn level(&mut self) -> Option<&mut Level<'a>> {
        self.levels.last_mut()
    }

    fn frame(&mut self) -> Option<&mut Frame> {
        self.level().and_then(|level| level.frames.last_mut())
    }

    pub(super) fn last(&self) -> Last {
        self.levels.last().map_or(Last::Other, |level| level.last)
    }

    pub(super) fn after_operand(&self) -> bool {
        matches!(self.last(), Last::Operand | Last::Literal | Last::Closed)
    }

    pub(super) fn set_last(&mut self, last: Last) {
        if let Some(level) = self.level() {
            level.last = last;
            level.attribute = None;
        }
    }

    /// A group token: its tokens are read next.
    pub(super) fn open_group(&mut self, group: Group) {
        let restore = self.level().and_then(|level| {
            let attribute = level.attribute.take();
            attribute.filter(|_| group.delimiter() == Delimiter::Bracket)
        });
        self.push_level(Box::new(group.stream().into_iter()), restore);
    }

    /// The end of the tokens of a group: the group is an operand, except
    /// the group of an attribute.
    pub(super) fn end_group(&mut self) {
        if let Some(level) = self.levels.pop() {
            let weights: usize = level.frames.iter().map(Frame::weight).sum();
            self.depth -= weights;
            self.set_last(level.restore.unwrap_or(Last::Operand));
        }
    }

    pub(super) fn prefix(&mut self, count: usize) {
        if let Some(frame) = self.frame() {
            frame.prefix += count;
            self.depth += count;
        }
    }

    /// A tail form: it takes in the prefix forms before it.
    pub(super) fn tail(&mut self) {
        if let Some(frame) = self.frame() {
            frame.tail += frame.prefix + 1;
            frame.prefix = 0;
            self.depth += 1;
        }
    }

    pub(super) fn close_prefix(&mut self) {
        if let Some(frame) = self.frame() {
            let prefix = std::mem::take(&mut frame.prefix);
            self.depth -= prefix;
        }
    }

    /// `,`: the forms of the frame close.
    pub(super) fn close_forms(&mut self) {
        if let Some(frame) = self.frame() {
            let forms = frame.prefix + frame.tail;
            frame.prefix = 0;
            frame.tail = 0;
            self.depth -= forms;
        }
    }

    /// `;`, `=>` or the next item: each form and each bracket of the group
    /// closes.
    pub(super) fn statement_end(&mut self) {
        let Some(level) = self.levels.last_mut() else {
            return;
        };
        while level.frames.len() > 1 {
            if let Some(frame) = level.frames.pop() {
                self.depth -= frame.weight();
            }
        }
        self.close_forms();
    }

    pub(super) fn push_frame(&mut self, kind: Kind) {
        if let Some(level) = self.level() {
            level.frames.push(Frame::new(kind));
            self.depth += 1;
        }
    }

    /// Closes the generic bracket on top, if there is one, and gives its
    /// kind. Its open forms go to the frame around it: the `<` can be a
    /// comparison, and the `>` a shift, so `syn` can still be inside them.
    pub(super) fn close_angle(&mut self) -> Option<Kind> {
        let level = self.levels.last_mut()?;
        let kind = level.frames.last().map(|frame| frame.kind)?;
        if level.frames.len() > 1 && matches!(kind, Kind::Angle | Kind::Binder) {
            if let Some(frame) = level.frames.pop()
                && let Some(around) = level.frames.last_mut()
            {
                around.prefix += frame.prefix;
                around.tail += frame.tail;
                self.depth -= 1;
            }
            return Some(kind);
        }
        None
    }

    pub(super) fn top_is_pipe(&self) -> bool {
        self.levels
            .last()
            .and_then(|level| level.frames.last())
            .is_some_and(|frame| frame.kind == Kind::Pipe)
    }

    /// A binary operator: after an operand, the prefix forms close.
    pub(super) fn binary(&mut self) {
        if self.after_operand() {
            self.close_prefix();
        }
        self.set_last(Last::Other);
    }

    /// One `|`: the end of the parameters of a closure (a tail form), the
    /// start of the parameters, or a binary operator.
    pub(super) fn pipe(&mut self) {
        if self.top_is_pipe() {
            if let Some(level) = self.level()
                && let Some(frame) = level.frames.pop()
            {
                self.depth -= frame.weight();
            }
            self.tail();
            self.set_last(Last::Other);
        } else if self.after_operand() && self.last() != Last::Closed {
            self.binary();
        } else {
            self.push_frame(Kind::Pipe);
            self.set_last(Last::Other);
        }
    }
}
