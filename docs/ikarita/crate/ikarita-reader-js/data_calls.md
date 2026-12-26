---
type: Part
title: "module ikarita-reader-js::data_calls"
description: "What a file says about the tables of a database and about the side that runs it: the tables of Drizzle, the queries of Prisma and Drizzle, and `\"use client\"` or `\"use server\"`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::data_calls`

# module `ikarita-reader-js::data_calls`

- Kind: module
- Code: [`crates/reader-js/src/data_calls.rs`](../../../../crates/reader-js/src/data_calls.rs)

## What it does

> What a file says about the tables of a database and about the side that runs it: the tables of Drizzle, the queries of Prisma and Drizzle, and `"use client"` or `"use server"`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · path in the code · [`crates/reader-js/src/data_calls.rs:227`](../../../../crates/reader-js/src/data_calls.rs#L227)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/data_calls.rs:6`](../../../../crates/reader-js/src/data_calls.rs#L6)
- [module `ikarita-reader-js::relations`](relations.md) · approximate · path in the code · [`crates/reader-js/src/data_calls.rs:42`](../../../../crates/reader-js/src/data_calls.rs#L42)

Indirect: 40 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::parse`](parse.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:96`](../../../../crates/reader-js/src/parse.rs#L96)
- [module `ikarita-reader-js::request`](request.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-js/src/request.rs:11`](../../../../crates/reader-js/src/request.rs#L11)

Indirect: 27 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__blocks["module blocks"]
  crate__ikarita_reader_js__data_Ucalls["module data_calls"]:::this
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__relations["module relations"]
  crate__ikarita_reader_js__request["module request"]
  crate__ikarita_reader_js__data_Ucalls -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__data_Ucalls -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__data_Ucalls -.-> crate__ikarita_reader_js__relations
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__data_Ucalls
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__data_Ucalls
  classDef this stroke-width:3px
```
