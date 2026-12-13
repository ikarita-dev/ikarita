---
type: Part
title: "module ikarita-reader-rust::guard"
description: "The limits of a Rust file before the parse (04b, \"A file that the reader does not parse\")."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::guard`

# module `ikarita-reader-rust::guard`

- Kind: module
- Code: [`crates/reader-rust/src/guard.rs`](../../../../crates/reader-rust/src/guard.rs)

## What it does

> The limits of a Rust file before the parse (04b, "A file that the
> reader does not parse"). `syn` parses and walks by recursion, so a
> hostile file under 8 MiB can still need more stack than the thread has.
> The reader reads the tokens first, with a stack of its own, and
> measures the forms that make a deep recursion. A file over a limit
> counts as a file with a syntax error.
>
> Measured with `syn` 3.0.10 in a debug build on the stack of 1 GiB (the
> parse, a visit and the drop): nested `{`, `(` or `[` overflow from
> about 50 000 levels, nested `mod a {` from 28 000, nested generics
> `Vec<Vec<…>>` from 20 000, a run of `&` from 32 000, nested closures
> `|x| |x| …` from 67 000, `return return …` from 110 000, a chain of
> `a = a = …` from 130 000, a run of `!` or `-` from 260 000. A chain of
> a binary operator, of method calls, of fields or of `else if` does not
> overflow under 8 MiB. Each limit is at least 5 times below the
> measured overflow, and far above real code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-rust::scan`](scan.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/scan.rs:13`](../../../../crates/reader-rust/src/scan.rs#L13)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/source.rs:17`](../../../../crates/reader-rust/src/source.rs#L17)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__guard["module guard"]:::this
  crate__ikarita_reader_rust__scan["module scan"]
  crate__ikarita_reader_rust__source["module source"]
  crate__ikarita_reader_rust__scan -.-> crate__ikarita_reader_rust__guard
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__guard
  classDef this stroke-width:3px
```
