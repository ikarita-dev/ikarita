//! The size of the stack on which the reader parses (19a, 27a): tree-sitter
//! parses with a stack of its own, and the reader walks a tree with a
//! cursor, not by recursion; the large stack is a margin for the code of
//! the libraries. The thread is `ikarita_model::on_large_stack`.

/// The size of the stack: 256 MiB of virtual memory.
pub(crate) const STACK: usize = 256 << 20;
