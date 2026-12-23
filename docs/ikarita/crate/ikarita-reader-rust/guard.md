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
> as a file with a syntax error, with an entry of its own: a file that a
> limit refuses.
>
> The count is **monotone**: it never goes down on a guess about the
> grammar. The count at a token is the sum, over the open groups `()`
> `[]` `{}`, of 1 and the count of the group. In a group, each token that
> can make `syn` recurse adds to the count: each operator (`&&` adds 2),
> each `<` (a `>` that closes a `<` adds nothing), each `|`, and the words
> `if`, `match`, `while`, `in`, `let`, `return`, `break`, `yield`, `box`,
> `become` and `as`. After the word `use`, up to its `;`, each `::`
> adds 1, also in the `{}` groups of the use tree: `syn` parses a use
> tree by recursion. The count of a group ends with it, because the
> recursion of `syn` inside a group ends at its end. In a group the count
> goes down only where `syn` is surely back: at `;` to 0, at `,` to the
> count after the last mark that is still open, or to 0, and at the end
> of an item at an item level (see `items`; the body of a macro call,
> `m!{}`, ends no item). Each `<`
> marks, and a `>` takes off its mark. A joined operator applies the
> rule of each of its characters (see `punct`). A `|` marks as `syn`
> reads it: the first `|` of the parameters of a closure marks until the
> `|` that ends them, which adds 1; a `|` after
> an operand (a binary `|` or a `|` of a pattern) does not mark; a `|`
> that can be any of them marks until the `;`. The count can be too
> high, never too low. The differential test is the gate: the largest
> count times 4 is at least the depth of the tree of `syn`.
>
> The limit and the margin of the stack: see `DEPTH`. A chain of calls
> or indexes (`f()()`, `a[0][0]`) is outside the count (its `.` and `?`
> count): `syn` parses it in a loop (`trailer_helper`), and the release
> build holds a chain of 8 MiB.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-rust::comments`](comments.md) · approximate · `use` line · [`crates/reader-rust/src/comments.rs:10`](../../../../crates/reader-rust/src/comments.rs#L10)
- [module `ikarita-reader-rust::scan`](scan.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/scan.rs:14`](../../../../crates/reader-rust/src/scan.rs#L14)
- [module `ikarita-reader-rust::source`](source.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/source/parse.rs:14`](../../../../crates/reader-rust/src/source/parse.rs#L14)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__comments["module comments"]
  crate__ikarita_reader_rust__guard["module guard"]:::this
  crate__ikarita_reader_rust__scan["module scan"]
  crate__ikarita_reader_rust__source["module source"]
  crate__ikarita_reader_rust__comments -.-> crate__ikarita_reader_rust__guard
  crate__ikarita_reader_rust__scan -.-> crate__ikarita_reader_rust__guard
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__guard
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 0 related parts outside and 3 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_rust__guard ["module guard"]
    crate__ikarita_reader_rust__guard__frames["module frames"]
    crate__ikarita_reader_rust__guard__items["module items"]
    crate__ikarita_reader_rust__guard__punct["module punct"]
  end
  crate__ikarita_reader_rust__guard__frames -.-> crate__ikarita_reader_rust__guard__items
  crate__ikarita_reader_rust__guard__items -.-> crate__ikarita_reader_rust__guard__frames
  crate__ikarita_reader_rust__guard__punct -.-> crate__ikarita_reader_rust__guard__frames
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::guard::punct`](guard/punct.md) · The rules of the punctuation of the guard (see the guard). · uses 1, used by 0

### Row 2

- [module `ikarita-reader-rust::guard::frames`](guard/frames.md) · The levels and the count of the guard (see the guard). · uses 1, used by 2
- [module `ikarita-reader-rust::guard::items`](guard/items.md) · The end of an item in the guard (04b, "A file over a limit of depth"): at an item level, the count goes back to 0 when a `{}` group ends an item, because `syn` parses the items of a level in a loop (`File::parse`, `ItemImpl::parse`, …) and is back at that loop after the item. · uses 1, used by 1
