---
type: Part
title: "module ikarita-reader-go::request::reach::schema"
description: "Reads the tables that a Go repository makes, and finds the ones that a query names and that nothing makes."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::reach`](../reach.md) › module `ikarita-reader-go::request::reach::schema`

# module `ikarita-reader-go::request::reach::schema`

- Kind: module
- Code: [`crates/reader-go/src/request/reach/schema.rs`](../../../../../../crates/reader-go/src/request/reach/schema.rs)

## What it does

The description file:

> Reads the tables that a Go repository makes, and finds the ones that a query names and that nothing makes.

Written by claude-code/claude-opus-5-6 on 2026-12-29, for commit 8fab62d.

The doc comment:

> The tables that the repository makes, and the ones that a query names and
> that nothing makes (33e, 39d).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/reach/schema.rs:7`](../../../../../../crates/reader-go/src/request/reach/schema.rs#L7)
- [module `ikarita-reader-go::request::gorm`](../gorm.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/reach/schema.rs:10`](../../../../../../crates/reader-go/src/request/reach/schema.rs#L10)
- [module `ikarita-reader-go::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/reach/schema.rs:11`](../../../../../../crates/reader-go/src/request/reach/schema.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__request__gorm["module gorm"]:::outside
  crate__ikarita_reader_go__request__outline["module outline"]:::outside
  crate__ikarita_reader_go__request__reach__schema["module schema"]:::this
  crate__ikarita_reader_go__request__reach__schema -.-> crate__ikarita_model
  crate__ikarita_reader_go__request__reach__schema -.-> crate__ikarita_reader_go__request__gorm
  crate__ikarita_reader_go__request__reach__schema -.-> crate__ikarita_reader_go__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
