//! The size of the stack on which the Go reader parses and reads the Go
//! files and runs the patterns (05a). tree-sitter parses with a stack of
//! its own, and the code of the reader walks a tree with a cursor, not by
//! recursion; the large stack is a margin for the code of the libraries.
//! The thread is `ikarita_model::on_large_stack`.

/// The size of the stack: 256 MiB of virtual memory.
pub(crate) const STACK: usize = 256 << 20;
