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
>
> A `{}` group right after a `!` that can end the path of a macro call
> (a `!` that does not follow `->`, an operator, `,`, `=` or another
> token after which an operand starts) is the body of the macro: it
> ends no item and opens no item level, and the words of the item stay.
> In `syn` 3.0.10, the only `{}` group of a header of an item outside
> `<…>`, `()` and `[]` is the body of a type macro (`ty::ambig_ty`:
> `fn f() -> m!{} where impl A: B { … }`, `where m!{}: A`, `impl m!{}
> for X`): bounds, generics, where clauses, an ABI and a visibility
> have none. A `!` after `->` is the never type, so the body of
> `fn f() -> ! { … }` still ends its item. A macro call with braces at
> an item level (`m! { … }`) is an item that resets nothing; nothing
> adds up after it.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::guard::frames`](frames.md) · approximate · `use` line · [`crates/reader-rust/src/guard/items.rs:34`](../../../../../crates/reader-rust/src/guard/items.rs#L34)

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
