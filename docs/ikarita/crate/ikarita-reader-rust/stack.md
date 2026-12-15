---
type: Part
title: "module ikarita-reader-rust::stack"
description: "The size of the stack on which the Rust reader parses and walks the Rust files (04b, \"A file that the reader does not parse\")."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::stack`

# module `ikarita-reader-rust::stack`

- Kind: module
- Code: [`crates/reader-rust/src/stack.rs`](../../../../crates/reader-rust/src/stack.rs)

## What it does

> The size of the stack on which the Rust reader parses and walks the
> Rust files (04b, "A file that the reader does not parse"). `syn` parses
> by recursion, so a hostile file (50 000 `!` in one expression, 5 000
> nested modules) needs a deep stack. Measured with `syn` 3.0.10: at most
> 96 MiB in a release build. The debug build optimizes `syn`,
> `proc-macro2` and the reader (the root `Cargo.toml`), so that it needs
> the same stack and one limit of the guard holds in each build. The
> thread is `ikarita_model::on_large_stack`.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-rust::child`](child.md) · approximate · `use` line · [`crates/reader-rust/src/child.rs:15`](../../../../crates/reader-rust/src/child.rs#L15)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__child["module child"]
  crate__ikarita_reader_rust__stack["module stack"]:::this
  crate__ikarita_reader_rust__child -.-> crate__ikarita_reader_rust__stack
  classDef this stroke-width:3px
```
