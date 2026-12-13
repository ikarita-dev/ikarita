//! The size of the stack on which the Rust reader parses and walks the
//! Rust files (04b, "A file that the reader does not parse"). `syn` parses
//! by recursion, so a hostile file (50 000 `!` in one expression, 5 000
//! nested modules) needs a deep stack. Measured with `syn` 3.0.10: at most
//! 96 MiB in a release build. The debug build optimizes `syn`,
//! `proc-macro2` and the reader (the root `Cargo.toml`), so that it needs
//! the same stack and one limit of the guard holds in each build. The
//! thread is `ikarita_model::on_large_stack`.

/// The size of the stack: four times the measured need.
pub(crate) const STACK: usize = 1 << 30;
