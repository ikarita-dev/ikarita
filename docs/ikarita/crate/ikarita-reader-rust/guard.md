---
type: Part
title: "module ikarita-reader-rust::guard"
description: "The limit of depth of a Rust file before the parse (04b, \"A file that the reader does not parse\")."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::guard`

# module `ikarita-reader-rust::guard`

- Kind: module
- Code: [`crates/reader-rust/src/guard.rs`](../../../../crates/reader-rust/src/guard.rs)

## What it does

> The limit of depth of a Rust file before the parse (04b, "A file that
> the reader does not parse"). `syn` parses and walks by recursion, so a
> hostile file under 8 MiB can still need more stack than the thread has.
> The reader reads the tokens first, with a stack of its own, and counts
> each nesting that can make `syn` recurse. A file over the limit counts
> as a file with a syntax error.
>
> The count is **monotone**: it never goes down on a guess about the
> grammar. The count at a token is the sum, over the open groups `()`
> `[]` `{}`, of 1 and the count of the group. In a group, each token that
> can make `syn` recurse adds to the count: each operator (`&&` and `||`
> add 2), each `<` and `|` (a `>` that closes a `<` adds nothing), and the
> words `if`, `match`, `while`, `in`, `let`, `return`, `break`, `yield`,
> `box`, `become` and `as`. The count of a group ends with it, because
> the recursion of `syn` inside a group ends at its end. In a group the count goes down only where `syn`
> is surely back: at `;` to 0, and at `,` to the count after the last `<`
> or `|` that can still be open (each `<` and each `|` marks; a `>` takes
> off the mark of a `<`; a `|` keeps its mark, because the guard cannot
> know which `|` ends the parameters of a closure), or to 0. The count
> can be too high, never too low. The differential test is the gate: the
> largest count times 4 is at least the depth of the tree of `syn`.
>
> Measured with `syn` 3.0.10 in a debug build on the stack of 1 GiB (the
> parse, the walk and the visit of the reader): nested generics
> `Vec<Vec<…>>` overflow from 21 000 levels, `fn()->fn()->…` from
> 29 000, `impl Fn() -> impl Fn() -> …` from 27 000, `&'a &'a …`,
> `*const *const …` and `&&…` types from 33 000, nested `{` from 54 000,
> `match x { _ => match …` from 68 000, `|x| a + |x| a + …` from 48 000;
> each other measured form later. The limit times 4 is 1.3 times below
> the lowest of them; the largest count of 42 097 real files is 1 400.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-rust::scan`](scan.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/scan.rs:14`](../../../../crates/reader-rust/src/scan.rs#L14)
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

## Inside

This level has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_rust__guard ["module guard"]
    crate__ikarita_reader_rust__guard__frames["module frames"]
    crate__ikarita_reader_rust__guard__punct["module punct"]
  end
  crate__ikarita_reader_rust__guard__punct -.-> crate__ikarita_reader_rust__guard__frames
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::guard::punct`](guard/punct.md) · The rules of the punctuation of the guard (see the guard). · uses 1, used by 0

### Row 2

- [module `ikarita-reader-rust::guard::frames`](guard/frames.md) · The levels and the count of the guard (see the guard). · uses 0, used by 1
