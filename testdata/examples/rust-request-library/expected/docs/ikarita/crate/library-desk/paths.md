---
type: Part
title: "module library-desk::paths"
description: "The paths that more than one file uses."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::paths`

# module `library-desk::paths`

- Kind: module
- Code: [`src/paths.rs`](../../../../src/paths.rs)

## What it does

> The paths that more than one file uses.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `library-desk::books`](books.md) · approximate · `use` line, path in the code · [`src/books/mod.rs:6`](../../../../src/books/mod.rs#L6)
- [module `library-desk::routes`](routes.md) · approximate · `use` line, path in the code · [`src/routes.rs:10`](../../../../src/routes.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__library_desk__books["module books"]
  crate__library_desk__paths["module paths"]:::this
  crate__library_desk__routes["module routes"]
  crate__library_desk__books -.-> crate__library_desk__paths
  crate__library_desk__routes -.-> crate__library_desk__paths
  classDef this stroke-width:3px
```
