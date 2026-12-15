---
type: Part
title: "module ikarita-reader-go::tags"
description: "The tags of a Go package (05b, \"Tags\"): the one fixed list of module path families of important third-party Go modules, and their tags."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::tags`

# module `ikarita-reader-go::tags`

- Kind: module
- Code: [`crates/reader-go/src/tags.rs`](../../../../crates/reader-go/src/tags.rs)

## What it does

> The tags of a Go package (05b, "Tags"): the one fixed list of module
> path families of important third-party Go modules, and their tags.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-go::entries`](entries.md) · approximate · `use` line · [`crates/reader-go/src/entries.rs:14`](../../../../crates/reader-go/src/entries.rs#L14)
- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line · [`crates/reader-go/src/package.rs:13`](../../../../crates/reader-go/src/package.rs#L13)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/patterns/chi.rs:14`](../../../../crates/reader-go/src/patterns/chi.rs#L14)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__entries["module entries"]
  crate__ikarita_reader_go__package["module package"]
  crate__ikarita_reader_go__patterns["module patterns"]
  crate__ikarita_reader_go__tags["module tags"]:::this
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__tags
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__tags
  crate__ikarita_reader_go__patterns -.-> crate__ikarita_reader_go__tags
  classDef this stroke-width:3px
```
