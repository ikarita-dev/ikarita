---
type: Part
title: "module ikarita-reader-rust::child"
description: "The parse of the Rust reader in its parse child (04b, \"The parse child\"; 03e; D156, D163)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::child`

# module `ikarita-reader-rust::child`

- Kind: module
- Code: [`crates/reader-rust/src/child.rs`](../../../../crates/reader-rust/src/child.rs)

## What it does

> The parse of the Rust reader in its parse child (04b, "The parse
> child"; 03e; D156, D163). One request is one file: its path, the
> patterns of the crate, and whether the walk needs its facts. The reply
> holds the facts of the file, the summaries of the patterns from its
> tree and, for the path of a request, the outline of its functions (33d).
> The reader sends the requests to the parse child of the runner,
> or with no child serves them itself, with the same code.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/child.rs:11`](../../../../crates/reader-rust/src/child.rs#L11)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · `use` line · [`crates/reader-rust/src/child.rs:14`](../../../../crates/reader-rust/src/child.rs#L14)
- [module `ikarita-reader-rust::request`](request.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/child.rs:15`](../../../../crates/reader-rust/src/child.rs#L15)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line · [`crates/reader-rust/src/child.rs:16`](../../../../crates/reader-rust/src/child.rs#L16)
- [module `ikarita-reader-rust::stack`](stack.md) · approximate · `use` line · [`crates/reader-rust/src/child.rs:17`](../../../../crates/reader-rust/src/child.rs#L17)

Indirect: 18 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line · [`crates/reader-rust/src/source.rs:13`](../../../../crates/reader-rust/src/source.rs#L13)

Indirect: 15 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__child["module child"]:::this
  crate__ikarita_reader_rust__patterns["module patterns"]
  crate__ikarita_reader_rust__request["module request"]
  crate__ikarita_reader_rust__source["module source"]
  crate__ikarita_reader_rust__stack["module stack"]
  crate__ikarita_reader_rust__child -.-> crate__ikarita_model
  crate__ikarita_reader_rust__child -.-> crate__ikarita_reader_rust__patterns
  crate__ikarita_reader_rust__child -.-> crate__ikarita_reader_rust__request
  crate__ikarita_reader_rust__child -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__child -.-> crate__ikarita_reader_rust__stack
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__child
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
