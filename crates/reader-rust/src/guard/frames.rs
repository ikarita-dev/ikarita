//! The frames and the open forms of the guard, and the rules of the
//! punctuation (see the guard).

use std::iter::Peekable;

use proc_macro2::{Delimiter, Group, Punct, Spacing, TokenTree};

/// The kind of a frame.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Group,
    Angle,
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
    Literal,
    /// The word `else`.
    Else,
    /// A prefix `&` or `&&`.
    Amp,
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
    attribute: Option<Last>,
    /// For the group of an attribute: the last token of the group around it.
    restore: Option<Last>,
}

/// The state of the guard.
pub(super) struct Guard<'a> {
    pub levels: Vec<Level<'a>>,
    /// The sum of the weights of the open frames.
    pub depth: usize,
}

/// The operators of two or three characters.
const OPERATORS: [&str; 24] = [
    "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "..", "..=", "...", "+=", "-=", "*=",
    "/=", "%=", "^=", "&=", "|=", "<<", ">>", "<<=", ">>=",
];

/// The operators that open a tail form after an operand.
const TAIL: [&str; 13] = [
    "=", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<=", ">>=", "->", "@",
];

impl<'a> Guard<'a> {
    /// The guard of the tokens of a file.
    pub(super) fn new(tokens: Box<dyn Iterator<Item = TokenTree> + 'a>) -> Self {
        let mut guard = Guard {
            levels: Vec::new(),
            depth: 0,
        };
        guard.push_level(tokens, None);
        guard
    }

    fn push_level(
        &mut self,
        tokens: Box<dyn Iterator<Item = TokenTree> + 'a>,
        restore: Option<Last>,
    ) {
        self.levels.push(Level {
            tokens: tokens.peekable(),
            frames: vec![Frame::new(Kind::Group)],
            last: Last::Other,
            attribute: None,
            restore,
        });
        self.depth += 1;
    }

    fn level(&mut self) -> Option<&mut Level<'a>> {
        self.levels.last_mut()
    }

    fn frame(&mut self) -> Option<&mut Frame> {
        self.level().and_then(|level| level.frames.last_mut())
    }

    pub(super) fn last(&self) -> Last {
        self.levels.last().map_or(Last::Other, |level| level.last)
    }

    pub(super) fn after_operand(&self) -> bool {
        matches!(self.last(), Last::Operand | Last::Literal)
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

    fn close_prefix(&mut self) {
        if let Some(frame) = self.frame() {
            let prefix = std::mem::take(&mut frame.prefix);
            self.depth -= prefix;
        }
    }

    /// `,`: the forms of the frame close.
    fn close_forms(&mut self) {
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

    fn push_frame(&mut self, kind: Kind) {
        if let Some(level) = self.level() {
            level.frames.push(Frame::new(kind));
            self.depth += 1;
        }
    }

    /// Closes the generic bracket on top, if there is one.
    fn close_angle(&mut self) -> bool {
        let Some(level) = self.levels.last_mut() else {
            return false;
        };
        if level.frames.len() > 1 && level.frames.last().is_some_and(|f| f.kind == Kind::Angle) {
            if let Some(frame) = level.frames.pop() {
                self.depth -= frame.weight();
            }
            return true;
        }
        false
    }

    fn top_is_pipe(&self) -> bool {
        self.levels
            .last()
            .and_then(|level| level.frames.last())
            .is_some_and(|frame| frame.kind == Kind::Pipe)
    }

    /// A binary operator: after an operand, the prefix forms close.
    fn binary(&mut self) {
        if self.after_operand() {
            self.close_prefix();
        }
        self.set_last(Last::Other);
    }

    /// One `|`: the end of the parameters of a closure (a tail form), the
    /// start of the parameters, or a binary operator.
    fn pipe(&mut self) {
        if self.top_is_pipe() {
            if let Some(level) = self.level()
                && let Some(frame) = level.frames.pop()
            {
                self.depth -= frame.weight();
            }
            self.tail();
            self.set_last(Last::Other);
        } else if self.after_operand() {
            self.binary();
        } else {
            self.push_frame(Kind::Pipe);
            self.set_last(Last::Other);
        }
    }
}

/// The operator that starts with this punctuation, with the joined
/// punctuation after it.
fn operator(first: &Punct, tokens: &mut Tokens) -> String {
    let mut operator = first.as_char().to_string();
    let mut spacing = first.spacing();
    while spacing == Spacing::Joint {
        let Some(TokenTree::Punct(next)) = tokens.peek() else {
            break;
        };
        let longer = format!("{operator}{}", next.as_char());
        if !OPERATORS.contains(&longer.as_str()) {
            break;
        }
        spacing = next.spacing();
        operator = longer;
        tokens.next();
    }
    operator
}

/// The rules of one punctuation token.
pub(super) fn punct(guard: &mut Guard, first: &Punct) {
    let Some(level) = guard.level() else {
        return;
    };
    if first.as_char() == '\'' {
        // A lifetime or a label: no form. A label after an operand starts
        // a statement.
        level.tokens.next();
        let label = matches!(level.tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == Spacing::Alone);
        if label && guard.after_operand() {
            guard.statement_end();
            guard.set_last(Last::Other);
        }
        return;
    }
    let attribute = level.attribute;
    let operator = operator(first, &mut level.tokens);
    let prefix = !guard.after_operand();
    match operator.as_str() {
        "#" => {
            let last = guard.last();
            guard.set_last(Last::Other);
            if let Some(level) = guard.level() {
                level.attribute = Some(last);
            }
        }
        "!" if attribute.is_some() => {
            if let Some(level) = guard.level() {
                level.attribute = attribute;
            }
        }
        ";" | "=>" => {
            guard.statement_end();
            guard.set_last(Last::Other);
        }
        "," => {
            guard.close_forms();
            guard.set_last(Last::Other);
        }
        "<" | "<<" => {
            guard.push_frame(Kind::Angle);
            if operator == "<<" {
                guard.push_frame(Kind::Angle);
            }
            guard.set_last(Last::Other);
        }
        ">" | ">>" => {
            let mut closed = guard.close_angle();
            if operator == ">>" {
                closed |= guard.close_angle();
            }
            if closed {
                guard.set_last(Last::Operand);
            } else {
                guard.binary();
            }
        }
        "|" => guard.pipe(),
        "||" if prefix || guard.top_is_pipe() => {
            guard.pipe();
            guard.pipe();
        }
        "&" | "&&" | "*" | "-" | "!" if prefix => {
            guard.prefix(if operator == "&&" { 2 } else { 1 });
            let amp = operator.starts_with('&');
            guard.set_last(if amp { Last::Amp } else { Last::Other });
        }
        // The `!` of a macro call: the call goes on.
        "!" | "." | "::" | "$" => guard.set_last(Last::Other),
        "?" => guard.set_last(Last::Operand),
        ".." | "..=" | "..." if prefix => {
            guard.tail();
            guard.set_last(Last::Other);
        }
        _ if TAIL.contains(&operator.as_str()) => {
            if !prefix {
                guard.close_prefix();
            }
            guard.tail();
            guard.set_last(Last::Other);
        }
        _ => guard.binary(),
    }
}
