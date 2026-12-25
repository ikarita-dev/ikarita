---
type: Part
title: "module ikarita-reader-go::folders::embed"
description: "The folders of `//go:embed` in one file (28a, D715): each variable with its patterns, and where its value goes: to a file server, to a template engine, or to another name of the package."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::folders`](../folders.md) › module `ikarita-reader-go::folders::embed`

# module `ikarita-reader-go::folders::embed`

- Kind: module
- Code: [`crates/reader-go/src/folders/embed.rs`](../../../../../crates/reader-go/src/folders/embed.rs)

## What it does

> The folders of `//go:embed` in one file (28a, D715): each variable with its patterns, and where its value goes: to a file server, to a template engine, or to another name of the package.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/folders/embed.rs:5`](../../../../../crates/reader-go/src/folders/embed.rs#L5)
- [module `ikarita-reader-go::folders::mount`](mount.md) · approximate · `use` line · [`crates/reader-go/src/folders/embed.rs:8`](../../../../../crates/reader-go/src/folders/embed.rs#L8)
- [module `ikarita-reader-go::folders::path`](path.md) · approximate · `use` line · [`crates/reader-go/src/folders/embed.rs:9`](../../../../../crates/reader-go/src/folders/embed.rs#L9)
- [module `ikarita-reader-go::patterns`](../patterns.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/folders/embed.rs:11`](../../../../../crates/reader-go/src/folders/embed.rs#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-go::folders::resolve`](resolve.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/folders/resolve.rs:10`](../../../../../crates/reader-go/src/folders/resolve.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__folders__embed["module embed"]:::this
  crate__ikarita_reader_go__folders__mount["module mount"]
  crate__ikarita_reader_go__folders__path["module path"]
  crate__ikarita_reader_go__folders__resolve["module resolve"]
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  crate__ikarita_reader_go__folders__embed -.-> crate__ikarita_model
  crate__ikarita_reader_go__folders__embed -.-> crate__ikarita_reader_go__folders__mount
  crate__ikarita_reader_go__folders__embed -.-> crate__ikarita_reader_go__folders__path
  crate__ikarita_reader_go__folders__embed -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__folders__resolve -.-> crate__ikarita_reader_go__folders__embed
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
