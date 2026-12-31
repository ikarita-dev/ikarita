//! What the code does with a table, with its words in the pictures.

/// What the code does with a table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Access {
    pub reads: bool,
    pub writes: bool,
}

impl Access {
    pub(in crate::request) fn and(self, other: Access) -> Access {
        Access {
            reads: self.reads || other.reads,
            writes: self.writes || other.writes,
        }
    }

    /// The word of a line.
    pub(in crate::request) fn verb(self) -> Option<&'static str> {
        match (self.reads, self.writes) {
            (true, true) => Some("reads and writes"),
            (true, false) => Some("reads"),
            (false, true) => Some("writes"),
            (false, false) => None,
        }
    }

    /// The word beside the name of a table.
    pub(in crate::request) fn state(self) -> &'static str {
        match (self.reads, self.writes) {
            (true, true) => "read and written",
            (false, true) => "written",
            (true, false) => "read",
            (false, false) => "",
        }
    }
}
