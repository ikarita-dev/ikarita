---
type: Part
title: "module ikarita-reader-js::prisma"
description: "The provider of a Prisma schema (21a, \"The Prisma provider\"): the reader reads a schema as text and finds the line `provider = \"<value>\"` of each block `datasource <name> {`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::prisma`

# module `ikarita-reader-js::prisma`

- Kind: module
- Code: [`crates/reader-js/src/prisma.rs`](../../../../crates/reader-js/src/prisma.rs)

## What it does

> The provider of a Prisma schema (21a, "The Prisma provider"): the
> reader reads a schema as text and finds the line `provider = "<value>"`
> of each block `datasource <name> {`. No reader parses it in any other
> way.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/prisma.rs:8`](../../../../crates/reader-js/src/prisma.rs#L8)

## Used by

- [module `ikarita-reader-js::packages`](packages.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/packages.rs:17`](../../../../crates/reader-js/src/packages.rs#L17)
- [module `ikarita-reader-js::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/tables.rs:50`](../../../../crates/reader-js/src/request/tables.rs#L50)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · path in the code · [`crates/reader-js/src/scan.rs:37`](../../../../crates/reader-js/src/scan.rs#L37)

Indirect: 39 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__packages["module packages"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__prisma["module prisma"]:::this
  crate__ikarita_reader_js__request["module request"]
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__packages -.-> crate__ikarita_reader_js__prisma
  crate__ikarita_reader_js__prisma -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__prisma
  crate__ikarita_reader_js__scan -.-> crate__ikarita_reader_js__prisma
  classDef this stroke-width:3px
```
