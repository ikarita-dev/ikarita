---
type: Part
title: "module ikarita-reader-rust::guard::items"
description: "The end of an item in the guard (04b, \"A file over a limit of depth\"): at an item level, the count goes back to 0 when a `{}` group ends an item, because `syn` parses the items of a level in a loop (`File::parse`, `ItemImpl::parse`, …) and is back at that loop after the item."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::guard`](../guard.md) › module `ikarita-reader-rust::guard::items`

# module `ikarita-reader-rust::guard::items`

- Kind: module
- Code: [`crates/reader-rust/src/guard/items.rs`](../../../../../crates/reader-rust/src/guard/items.rs)

## What it does

> The end of an item in the guard (04b, "A file over a limit of
> depth"): at an item level, the count goes back to 0 when a `{}` group
> ends an item, because `syn` parses the items of a level in a loop
> (`File::parse`, `ItemImpl::parse`, …) and is back at that loop after
> the item.
>
> An **item level** is the file, and the body of an item whose header
> has `impl`, `trait`, `mod` or `extern` and none of `fn`, `struct`,
> `enum` and `union`. A block (the body of a function, a closure, a
> `match`) is never an item level: there a `{}` group can be followed by
> more of an expression (`|| {a} + b`, `-{a}.f(…)`).
>
> At an item level, a `{}` group ends an item when no `<` is open (a
> `{}` group inside `<…>` is a const argument of the header:
> `impl A<{1}> for B {}`) and no `=` was read outside a `<…>` since the
> last reset (after `=`, an expression of a `const`, a `static` or a
> `type` can go on after a `{}` group). A `=` inside `<…>` binds a type
> or gives a default (`Iterator<Item = u8>`); it opens no expression of
> the item.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::guard::frames`](frames.md) · approximate · `use` line · [`crates/reader-rust/src/guard/items.rs:21`](../../../../../crates/reader-rust/src/guard/items.rs#L21)

## Used by

- [module `ikarita-reader-rust::guard::frames`](frames.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/guard/frames.rs:9`](../../../../../crates/reader-rust/src/guard/frames.rs#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__guard__frames["module frames"]
  crate__ikarita_reader_rust__guard__items["module items"]:::this
  crate__ikarita_reader_rust__guard__frames -.-> crate__ikarita_reader_rust__guard__items
  crate__ikarita_reader_rust__guard__items -.-> crate__ikarita_reader_rust__guard__frames
  classDef this stroke-width:3px
```
