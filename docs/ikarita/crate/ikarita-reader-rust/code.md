---
type: Part
title: "module ikarita-reader-rust::code"
description: "What the relations need from the code of one scope (04c): the code of a file without the inline modules in it, or the body of one inline module."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::code`

# module `ikarita-reader-rust::code`

- Kind: module
- Code: [`crates/reader-rust/src/code.rs`](../../../../crates/reader-rust/src/code.rs)

## What it does

> What the relations need from the code of one scope (04c): the code of
> a file without the inline modules in it, or the body of one inline
> module. A scope holds its `use` paths, the other paths with two names
> or more, the binding calls and, at the top of a file, the items
> `extern crate x as y;`. The paths inside attributes, in a visibility
> and inside a macro call are not visited, and no test item is visited.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/code.rs:17`](../../../../crates/reader-rust/src/code.rs#L17)
- [module `ikarita-reader-rust::attrs`](attrs.md) · approximate · `use` line · [`crates/reader-rust/src/code.rs:19`](../../../../crates/reader-rust/src/code.rs#L19)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line · [`crates/reader-rust/src/code.rs:20`](../../../../crates/reader-rust/src/code.rs#L20)

Indirect: 15 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::entries`](entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:59`](../../../../crates/reader-rust/src/entries.rs#L59)
- [module `ikarita-reader-rust::lookup`](lookup.md) · approximate · `use` line · [`crates/reader-rust/src/lookup.rs:14`](../../../../crates/reader-rust/src/lookup.rs#L14)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:9`](../../../../crates/reader-rust/src/parts.rs#L9)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/patterns/tauri.rs:12`](../../../../crates/reader-rust/src/patterns/tauri.rs#L12)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/source.rs:14`](../../../../crates/reader-rust/src/source.rs#L14)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · `use` line · [`crates/reader-rust/src/uses.rs:13`](../../../../crates/reader-rust/src/uses.rs#L13)
- [module `ikarita-reader-rust::walk`](walk.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/walk.rs:13`](../../../../crates/reader-rust/src/walk.rs#L13)

Indirect: 6 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_rust__code ["module code"]
    crate__ikarita_reader_rust__code__budget["module budget"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::code::budget`](code/budget.md) · The budget of paths of one file (04c, "The budget of paths"): the reader keeps at most `PATHS` code facts of one file, over all its scopes. · uses 0, used by 0
