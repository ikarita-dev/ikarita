---
type: Part
title: "module ikarita-reader-go::folders::mount"
description: "The path where a Go program serves a folder (28a, D718): from the call around the file server, through `http.StripPrefix`, the call of the router and one name."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::folders`](../folders.md) › module `ikarita-reader-go::folders::mount`

# module `ikarita-reader-go::folders::mount`

- Kind: module
- Code: [`crates/reader-go/src/folders/mount.rs`](../../../../../crates/reader-go/src/folders/mount.rs)

## What it does

> The path where a Go program serves a folder (28a, D718): from the call around the file server, through `http.StripPrefix`, the call of the router and one name.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::patterns`](../patterns.md) · approximate · `use` line · [`crates/reader-go/src/folders/mount.rs:6`](../../../../../crates/reader-go/src/folders/mount.rs#L6)

## Used by

- [module `ikarita-reader-go::folders::embed`](embed.md) · approximate · `use` line · [`crates/reader-go/src/folders/embed.rs:8`](../../../../../crates/reader-go/src/folders/embed.rs#L8)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__folders__embed["module embed"]
  crate__ikarita_reader_go__folders__mount["module mount"]:::this
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  crate__ikarita_reader_go__folders__embed -.-> crate__ikarita_reader_go__folders__mount
  crate__ikarita_reader_go__folders__mount -.-> crate__ikarita_reader_go__patterns
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
