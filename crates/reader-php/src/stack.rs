/// The size of the stack on which the reader parses: a margin for the code
/// of the libraries, because the reader itself does not walk by recursion.
pub(crate) const STACK: usize = 256 << 20;
