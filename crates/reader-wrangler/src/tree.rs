//! The tree of values of one Wrangler file (06a, "The parse"): the same
//! shape for TOML, JSON and JSONC, with the line of each key and of each
//! value. The reader reads only this tree, never the parser types.

/// One value with the line where it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Node {
    pub line: u32,
    pub value: Value,
}

/// The values that the reader tells apart. Each other value (a number, a
/// boolean, null, a date) is `Other`: the reader never reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    /// A TOML table or a JSON object. Each key is there one time: in
    /// JSON, the last of two equal keys wins (06a).
    Table(Vec<Member>),
    List(Vec<Node>),
    Text(String),
    Other,
}

/// One key of a table, with the line of the key and its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Member {
    pub key: String,
    pub line: u32,
    pub node: Node,
}

/// A file that the parser refuses: the line that the parser reports, or
/// none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ParseError {
    pub line: Option<u32>,
}

impl Node {
    /// The members of a table, or `None` for each other value.
    pub(crate) fn members(&self) -> Option<&[Member]> {
        match &self.value {
            Value::Table(members) => Some(members),
            _ => None,
        }
    }

    /// The member of a table with this key.
    pub(crate) fn member(&self, key: &str) -> Option<&Member> {
        self.members()?.iter().find(|member| member.key == key)
    }
}

/// The line of each byte of a text: 1 plus the number of LF bytes before
/// it (06a). A CR changes nothing.
pub(crate) struct Lines {
    starts: Vec<usize>,
}

impl Lines {
    pub(crate) fn new(text: &str) -> Self {
        let starts = text
            .bytes()
            .enumerate()
            .filter(|(_, byte)| *byte == b'\n')
            .map(|(at, _)| at + 1)
            .collect();
        Lines { starts }
    }

    /// The line of the byte at `offset`.
    pub(crate) fn line(&self, offset: usize) -> u32 {
        let before = self.starts.partition_point(|start| *start <= offset);
        u32::try_from(before + 1).unwrap_or(u32::MAX)
    }
}

#[cfg(test)]
mod tests;
