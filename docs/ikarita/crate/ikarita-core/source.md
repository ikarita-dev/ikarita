---
type: Part
title: "module ikarita-core::source"
description: "The bytes of the files of a tree."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::source`

# module `ikarita-core::source`

- Kind: module
- Code: [`crates/core/src/source.rs`](../../../../crates/core/src/source.rs)

## What it does

> The bytes of the files of a tree. The core reads the files of a tree
> to compute their hashes (07a); it writes no file (16a).

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:31`](../../../../crates/core/src/build.rs#L31)
- [module `ikarita-core::content`](content.md) · approximate · `use` line · [`crates/core/src/content.rs:12`](../../../../crates/core/src/content.rs#L12)
- [module `ikarita-core::differs`](differs.md) · approximate · `use` line · [`crates/core/src/differs.rs:16`](../../../../crates/core/src/differs.rs#L16)
- [module `ikarita-core::entries`](entries.md) · approximate · `use` line · [`crates/core/src/entries.rs:15`](../../../../crates/core/src/entries.rs#L15)
- [module `ikarita-core::error`](error.md) · approximate · `use` line · [`crates/core/src/error.rs:9`](../../../../crates/core/src/error.rs#L9)

Indirect: 24 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__content["module content"]
  crate__ikarita_core__differs["module differs"]
  crate__ikarita_core__entries["module entries"]
  crate__ikarita_core__error["module error"]
  crate__ikarita_core__source["module source"]:::this
  crate__ikarita_core__build -.-> crate__ikarita_core__source
  crate__ikarita_core__content -.-> crate__ikarita_core__source
  crate__ikarita_core__differs -.-> crate__ikarita_core__source
  crate__ikarita_core__entries -.-> crate__ikarita_core__source
  crate__ikarita_core__error -.-> crate__ikarita_core__source
  classDef this stroke-width:3px
```
