---
type: Part
title: "module ikarita-reader-rust::walk"
description: "The module tree of one target (04b, \"The module tree\" and \"Test modules\"): from its root file, by `mod` items, in source order."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::walk`

# module `ikarita-reader-rust::walk`

- Kind: module
- Code: [`crates/reader-rust/src/walk.rs`](../../../../crates/reader-rust/src/walk.rs)

## What it does

> The module tree of one target (04b, "The module tree" and "Test
> modules"): from its root file, by `mod` items, in source order. Each
> `mod` item that is a module gives one occurrence; the merge makes the
> parts. The walk uses a stack of its own, not the recursion of Rust, so
> a long chain of files cannot overflow the stack of the thread. Each
> file is walked at most one time in each target.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/walk.rs:11`](../../../../crates/reader-rust/src/walk.rs#L11)
- [module `ikarita-reader-rust::code`](code.md) · approximate · `use` line · [`crates/reader-rust/src/walk.rs:13`](../../../../crates/reader-rust/src/walk.rs#L13)
- [module `ikarita-reader-rust::docs`](docs.md) · approximate · `use` line · [`crates/reader-rust/src/walk.rs:14`](../../../../crates/reader-rust/src/walk.rs#L14)
- [module `ikarita-reader-rust::module_ids`](module_ids.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/walk.rs:15`](../../../../crates/reader-rust/src/walk.rs#L15)
- [module `ikarita-reader-rust::resolve`](resolve.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/walk.rs:16`](../../../../crates/reader-rust/src/walk.rs#L16)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line · [`crates/reader-rust/src/walk.rs:17`](../../../../crates/reader-rust/src/walk.rs#L17)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::entries`](entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:54`](../../../../crates/reader-rust/src/entries.rs#L54)
- [module `ikarita-reader-rust::merge`](merge.md) · approximate · `use` line · [`crates/reader-rust/src/merge.rs:11`](../../../../crates/reader-rust/src/merge.rs#L11)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/parts.rs:15`](../../../../crates/reader-rust/src/parts.rs#L15)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · `use` line · [`crates/reader-rust/src/uses.rs:19`](../../../../crates/reader-rust/src/uses.rs#L19)

Indirect: 8 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
