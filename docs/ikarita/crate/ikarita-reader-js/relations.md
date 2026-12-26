---
type: Part
title: "module ikarita-reader-js::relations"
description: "The other tables that a query reads: `include: { team: true }` of Prisma and `with: { team: true }` of Drizzle, and the relations of a Drizzle schema that say which table such a name is (35c)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::relations`

# module `ikarita-reader-js::relations`

- Kind: module
- Code: [`crates/reader-js/src/relations.rs`](../../../../crates/reader-js/src/relations.rs)

## What it does

> The other tables that a query reads: `include: { team: true }` of Prisma and `with: { team: true }` of Drizzle, and the relations of a Drizzle schema that say which table such a name is (35c).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · `use` line · [`crates/reader-js/src/relations.rs:6`](../../../../crates/reader-js/src/relations.rs#L6)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/relations.rs:7`](../../../../crates/reader-js/src/relations.rs#L7)

Indirect: 40 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::data_calls`](data_calls.md) · approximate · path in the code · [`crates/reader-js/src/data_calls.rs:32`](../../../../crates/reader-js/src/data_calls.rs#L32)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:100`](../../../../crates/reader-js/src/parse.rs#L100)

Indirect: 26 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__blocks["module blocks"]
  crate__ikarita_reader_js__data_Ucalls["module data_calls"]
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__relations["module relations"]:::this
  crate__ikarita_reader_js__data_Ucalls -.-> crate__ikarita_reader_js__relations
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__relations
  crate__ikarita_reader_js__relations -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__relations -.-> crate__ikarita_reader_js__parse
  classDef this stroke-width:3px
```
