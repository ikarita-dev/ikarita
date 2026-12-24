---
type: Part
title: "module ikarita-reader-rust::code::folders"
description: "The folders that one scope reads or serves (28a, \"The second release\"): the calls of `std::fs` and `tokio::fs`, `include_str!`, `include_bytes!`, `include_dir!`, `rust-embed`, and the static folders of tower-http, Actix, Rocket and Warp, with the path where the code serves each one."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::code`](../code.md) › module `ikarita-reader-rust::code::folders`

# module `ikarita-reader-rust::code::folders`

- Kind: module
- Code: [`crates/reader-rust/src/code/folders.rs`](../../../../../crates/reader-rust/src/code/folders.rs)

## What it does

> The folders that one scope reads or serves (28a, "The second release"): the calls of `std::fs` and `tokio::fs`, `include_str!`, `include_bytes!`, `include_dir!`, `rust-embed`, and the static folders of tower-http, Actix, Rocket and Warp, with the path where the code serves each one.
>
> A macro call is read only for its path (28a). No test item is visited.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/code/folders.rs:13`](../../../../../crates/reader-rust/src/code/folders.rs#L13)
- [module `ikarita-reader-rust::attrs`](../attrs.md) · approximate · `use` line · [`crates/reader-rust/src/code/folders.rs:18`](../../../../../crates/reader-rust/src/code/folders.rs#L18)
- [module `ikarita-reader-rust::code::address`](address.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/code/folders.rs:16`](../../../../../crates/reader-rust/src/code/folders.rs#L16)
- [module `ikarita-reader-rust::code::budget`](budget.md) · approximate · `use` line · [`crates/reader-rust/src/code/folders.rs:17`](../../../../../crates/reader-rust/src/code/folders.rs#L17)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__attrs["module attrs"]:::outside
  crate__ikarita_reader_rust__code__address["module address"]
  crate__ikarita_reader_rust__code__budget["module budget"]
  crate__ikarita_reader_rust__code__folders["module folders"]:::this
  crate__ikarita_reader_rust__code__folders -.-> crate__ikarita_model
  crate__ikarita_reader_rust__code__folders -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__code__folders -.-> crate__ikarita_reader_rust__code__address
  crate__ikarita_reader_rust__code__folders -.-> crate__ikarita_reader_rust__code__budget
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita_reader_rust__code__folders ["module folders"]
    crate__ikarita_reader_rust__code__folders__mount["module mount"]
    crate__ikarita_reader_rust__code__folders__path["module path"]
    crate__ikarita_reader_rust__code__folders__text["module text"]
  end
  crate__ikarita_reader_rust__code__folders__path -.-> crate__ikarita_reader_rust__code__folders__text
  crate__ikarita_reader_rust__code__folders__text -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::code::folders::mount`](folders/mount.md) · The path where Rust code serves a folder (28a, D719): the pieces of a mount, and the calls in the value that a mount gets. · uses 0, used by 0
- [module `ikarita-reader-rust::code::folders::path`](folders/path.md) · The path of an expression (28a, D713): where it starts and its fixed text, through `Path::new`, `join`, `format!`, `concat!`, `env!("CARGO_MANIFEST_DIR")` and the names of the function and of the scope, at most 4. · uses 1, used by 0

### Row 2

- [module `ikarita-reader-rust::code::folders::text`](folders/text.md) · The text of a path while the reader follows it (28a, D713): its start, its fixed part, and whether a build writes it. · uses 1, used by 1
