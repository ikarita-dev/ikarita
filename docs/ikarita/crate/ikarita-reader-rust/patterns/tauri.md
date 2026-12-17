---
type: Part
title: "module ikarita-reader-rust::patterns::tauri"
description: "The pattern `tauri-command` (04d, \"Tauri commands\"): a function with `#[tauri::command]`, or with `#[command]` when the same file has a `use` item that imports `tauri::command`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::tauri`

# module `ikarita-reader-rust::patterns::tauri`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/tauri.rs`](../../../../../crates/reader-rust/src/patterns/tauri.rs)

## What it does

> The pattern `tauri-command` (04d, "Tauri commands"): a function with
> `#[tauri::command]`, or with `#[command]` when the same file has a
> `use` item that imports `tauri::command`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/tauri.rs:8`](../../../../../crates/reader-rust/src/patterns/tauri.rs#L8)
- [module `ikarita-reader-rust::code`](../code.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/patterns/tauri.rs:12`](../../../../../crates/reader-rust/src/patterns/tauri.rs#L12)
- [module `ikarita-reader-rust::patterns::syntax`](syntax.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/tauri.rs:10`](../../../../../crates/reader-rust/src/patterns/tauri.rs#L10)
- [module `ikarita-reader-rust::source`](../source.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/tauri.rs:13`](../../../../../crates/reader-rust/src/patterns/tauri.rs#L13)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__code["module code"]:::outside
  crate__ikarita_reader_rust__patterns__syntax["module syntax"]
  crate__ikarita_reader_rust__patterns__tauri["module tauri"]:::this
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__patterns__tauri -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__tauri -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__patterns__tauri -.-> crate__ikarita_reader_rust__patterns__syntax
  crate__ikarita_reader_rust__patterns__tauri -.-> crate__ikarita_reader_rust__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
