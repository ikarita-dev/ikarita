---
type: Part
title: "module ikarita-reader-go::request::reach::kept"
description: "Finds the functions that a variable of a Go package keeps in a list or a map, so that the map shows, as approximate, what a request can run through it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::reach`](../reach.md) › module `ikarita-reader-go::request::reach::kept`

# module `ikarita-reader-go::request::reach::kept`

- Kind: module
- Code: [`crates/reader-go/src/request/reach/kept.rs`](../../../../../../crates/reader-go/src/request/reach/kept.rs)

## What it does

The description file:

> Finds the functions that a variable of a Go package keeps in a list or a map, so that the map shows, as approximate, what a request can run through it.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit bd2454f.

The doc comment:

> The functions that a variable of a package keeps in a list or a map
> (33e, D872): `var rules = map[string]rule{"trim": {apply: trim}}`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::request::handlers`](../handlers.md) · approximate · `use` line · [`crates/reader-go/src/request/reach/kept.rs:7`](../../../../../../crates/reader-go/src/request/reach/kept.rs#L7)
- [module `ikarita-reader-go::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/reach/kept.rs:8`](../../../../../../crates/reader-go/src/request/reach/kept.rs#L8)
- [module `ikarita-reader-go::request::values`](../values.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/reach/kept.rs:9`](../../../../../../crates/reader-go/src/request/reach/kept.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__request__handlers["module handlers"]:::outside
  crate__ikarita_reader_go__request__outline["module outline"]:::outside
  crate__ikarita_reader_go__request__reach__kept["module kept"]:::this
  crate__ikarita_reader_go__request__values["module values"]:::outside
  crate__ikarita_reader_go__request__reach__kept -.-> crate__ikarita_reader_go__request__handlers
  crate__ikarita_reader_go__request__reach__kept -.-> crate__ikarita_reader_go__request__outline
  crate__ikarita_reader_go__request__reach__kept -.-> crate__ikarita_reader_go__request__values
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
