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
> The count at a token is the sum, over the open frames, of 1 for the
> frame and of its open forms. A frame is a group `()` `[]` `{}`, a
> generic bracket `<…>`, or the parameters `|…|` of a closure. A form
> is open from its token to the end of the expression, type or pattern
> that holds it:
>
> - a **prefix** form (`!`, `-`, `*`, `&`, `let`, `dyn`, `for`, …)
>   closes at the next binary operator after an operand;
> - a **tail** form (`return`, `break`, `yield`, `in`, `if`, `match`,
>   `while`, a closure, a prefix `..`, `=`, `+=`, `->`, `@`) holds the
>   rest of its frame, and takes in the prefix forms before it: `syn`
>   parses a condition through each binary operator up to its block.
>
> A `<…>` after `for`, `impl` or `unsafe` holds binders, and the type
> goes on after it. A `>` that closes a `<…>` gives its open forms to
> the frame around it, and the punctuation after it counts as a prefix
> too, because the `<` can be a comparison and the `>` a shift. `;`,
> `=>`, and a word or a literal after an operand that cannot go on with
> it (the next item or statement; not after such a `>`) close each form
> and each bracket of the group; `,` closes the forms of its frame. A
> count is never lowered while `syn` can still be inside the form: the
> count can be too high, never too low.
>
> Measured with `syn` 3.0.10 in a debug build on the stack of 1 GiB (the
> parse, the walk and the visit of the reader): nested generics
> `Vec<Vec<…>>` overflow from 21 000 levels, `fn()->fn()->…` from
> 29 000, `impl Fn() -> impl Fn() -> …` from 27 000, `&'a &'a …`,
> `*const *const …` and `&&…` types from 33 000, nested `{` from 54 000,
> `match x { _ => match …` from 68 000, `|x| a + |x| a + …` from 48 000;
> each other measured form later. The limit is 5 times below the lowest
> of them, and far above real code.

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

- [module `ikarita-reader-rust::guard::frames`](guard/frames.md) · The frames and the open forms of the guard (see the guard). · uses 0, used by 1
