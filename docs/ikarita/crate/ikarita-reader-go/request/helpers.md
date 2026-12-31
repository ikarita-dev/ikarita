---
type: Part
title: "module ikarita-reader-go::request::helpers"
description: "The packages that only help the tests (33e): Go does not say so in the name of a file, as it does for `_test.go`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::helpers`

# module `ikarita-reader-go::request::helpers`

- Kind: module
- Code: [`crates/reader-go/src/request/helpers.rs`](../../../../../crates/reader-go/src/request/helpers.rs)

## What it does

> The packages that only help the tests (33e): Go does not say so in the
> name of a file, as it does for `_test.go`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/helpers.rs:6`](../../../../../crates/reader-go/src/request/helpers.rs#L6)
- [module `ikarita-reader-go::package`](../package.md) · approximate · `use` line · [`crates/reader-go/src/request/helpers.rs:8`](../../../../../crates/reader-go/src/request/helpers.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__package["module package"]:::outside
  crate__ikarita_reader_go__request__helpers["module helpers"]:::this
  crate__ikarita_reader_go__request__helpers -.-> crate__ikarita_model
  crate__ikarita_reader_go__request__helpers -.-> crate__ikarita_reader_go__package
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
