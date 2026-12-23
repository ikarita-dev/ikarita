//! The parse of JSON and JSONC (06a, "The parse"), for example
//! `wrangler.jsonc`, `package.json` and `tsconfig.json` (19a):
//! JSON with `//` and `/* */` comments and with a trailing comma after the
//! last item of a list or an object, and no other extension. In an object
//! with two equal keys, the last key wins.
//!
//! The parser keeps the line of each key and value. It does not recurse:
//! the open lists and objects are on a stack of its own, which `DEPTH`
//! limits, so a hostile file gives a parse error, never a stack overflow.

mod scan;

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};

use crate::tree::{Lines, Member, Node, ParseError, Value};
use scan::Scanner;

/// The deepest nesting of lists and objects that the parser accepts. A
/// real Wrangler file has fewer than 10 levels; the limit also keeps the
/// drop of the tree, which recurses, shallow.
pub const DEPTH: usize = 1_000;

thread_local! {
    /// The hasher of the keys of an object.
    static HASHER: RandomState = RandomState::new();
}

/// One list or object that is open.
enum Open {
    List {
        line: u32,
        items: Vec<Node>,
    },
    Object {
        line: u32,
        members: Vec<Member>,
        /// The positions in `members` of the keys with each hash: each
        /// key is stored one time, in its member.
        index: HashMap<u64, Vec<usize>>,
        /// The key whose value comes next, with its line; `None` when no
        /// key waits for a value, the only state in which `}` can come.
        key: Option<(String, u32)>,
    },
}

/// The comments of a JSONC text that parses, as ranges of bytes; `None`
/// when it does not parse.
#[must_use]
pub fn comments(text: &str) -> Option<Vec<std::ops::Range<usize>>> {
    parse(text).ok()?;
    // The text parses, so each `"` outside a string and a comment starts a
    // string that ends.
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let start = at;
        match (bytes[at], bytes.get(at + 1)) {
            (b'"', _) => {
                at += 1;
                while at < bytes.len() && bytes[at] != b'"' {
                    at += 1 + usize::from(bytes[at] == b'\\');
                }
                at += 1;
            }
            (b'/', Some(b'/')) => {
                at = text[at..].find('\n').map_or(text.len(), |end| at + end);
                found.push(start..at);
            }
            (b'/', Some(b'*')) => {
                at = text[at + 2..]
                    .find("*/")
                    .map_or(text.len(), |end| at + end + 4);
                found.push(start..at);
            }
            _ => at += 1,
        }
    }
    Some(found)
}

/// The tree of a JSON or JSONC text.
pub fn parse(text: &str) -> Result<Node, ParseError> {
    let lines = Lines::new(text);
    let mut scan = Scanner {
        bytes: text.as_bytes(),
        at: 0,
        lines: &lines,
    };
    let mut stack: Vec<Open> = Vec::new();
    loop {
        scan.space()?;
        let line = lines.line(scan.at);
        let mut closing = match scan.peek() {
            Some(open @ (b'[' | b'{')) => {
                if stack.len() >= DEPTH {
                    return Err(scan.error());
                }
                scan.at += 1;
                scan.space()?;
                if open == b'[' {
                    stack.push(Open::List {
                        line,
                        items: Vec::new(),
                    });
                } else {
                    let key = if scan.peek() == Some(b'}') {
                        None
                    } else {
                        Some(key(&mut scan)?)
                    };
                    stack.push(Open::Object {
                        line,
                        members: Vec::new(),
                        index: HashMap::new(),
                        key,
                    });
                }
                if at_close(&stack, &scan) {
                    true
                } else {
                    continue;
                }
            }
            _ => {
                let node = scalar(&mut scan, line)?;
                match add(&mut stack, node, &mut scan)? {
                    Some(top) => return end(&mut scan, top),
                    None => at_close(&stack, &scan),
                }
            }
        };
        // Close each list or object that is complete, and add it to the
        // one around it.
        while closing {
            scan.at += 1;
            let node = match stack.pop() {
                Some(Open::List { line, items }) => Node {
                    line,
                    value: Value::List(items),
                },
                Some(Open::Object { line, members, .. }) => Node {
                    line,
                    value: Value::Table(members),
                },
                None => return Err(scan.error()),
            };
            match add(&mut stack, node, &mut scan)? {
                Some(top) => return end(&mut scan, top),
                None => closing = at_close(&stack, &scan),
            }
        }
    }
}

/// True when the next byte closes the innermost open list or object.
fn at_close(stack: &[Open], scan: &Scanner) -> bool {
    match stack.last() {
        Some(Open::List { .. }) => scan.peek() == Some(b']'),
        Some(Open::Object { key, .. }) => key.is_none() && scan.peek() == Some(b'}'),
        None => false,
    }
}

/// A value that holds no other value.
fn scalar(scan: &mut Scanner, line: u32) -> Result<Node, ParseError> {
    let value = match scan.peek() {
        Some(b'"') => Value::Text(scan.string()?),
        Some(b't') => scan.word(b"true")?,
        Some(b'f') => scan.word(b"false")?,
        Some(b'n') => scan.word(b"null")?,
        Some(b'-' | b'0'..=b'9') => scan.number()?,
        _ => return Err(scan.error()),
    };
    Ok(Node { line, value })
}

/// A key and its `:`, with the line of the key.
fn key(scan: &mut Scanner) -> Result<(String, u32), ParseError> {
    if scan.peek() != Some(b'"') {
        return Err(scan.error());
    }
    let line = scan.lines.line(scan.at);
    let key = scan.string()?;
    scan.space()?;
    if scan.peek() != Some(b':') {
        return Err(scan.error());
    }
    scan.at += 1;
    Ok((key, line))
}

/// Adds a complete value to the open list or object, and reads what
/// follows it: a comma and, in an object, the next key. The closing
/// bracket stays for the caller. Gives the value back when no list or
/// object is open: it is the top of the file.
fn add(stack: &mut [Open], node: Node, scan: &mut Scanner) -> Result<Option<Node>, ParseError> {
    let Some(open) = stack.last_mut() else {
        return Ok(Some(node));
    };
    scan.space()?;
    let close = match open {
        Open::List { items, .. } => {
            items.push(node);
            b']'
        }
        Open::Object {
            members,
            index,
            key,
            ..
        } => {
            let Some((name, line)) = key.take() else {
                return Err(scan.error());
            };
            let hash = HASHER.with(|hasher| hasher.hash_one(&name));
            let same = index.entry(hash).or_default();
            let found = same.iter().copied().find(|at| members[*at].key == name);
            let member = Member {
                key: name,
                line,
                node,
            };
            // The last of two equal keys wins (06a).
            match found {
                Some(at) => members[at] = member,
                None => {
                    same.push(members.len());
                    members.push(member);
                }
            }
            b'}'
        }
    };
    match scan.peek() {
        Some(b',') => {
            scan.at += 1;
            scan.space()?;
            if let Open::Object { key, .. } = open
                && scan.peek() != Some(b'}')
            {
                *key = Some(self::key(scan)?);
            }
            Ok(None)
        }
        Some(byte) if byte == close => Ok(None),
        _ => Err(scan.error()),
    }
}

/// After the top value: only white space and comments.
fn end(scan: &mut Scanner, top: Node) -> Result<Node, ParseError> {
    scan.space()?;
    if scan.at < scan.bytes.len() {
        return Err(scan.error());
    }
    Ok(top)
}

#[cfg(test)]
mod tests;
