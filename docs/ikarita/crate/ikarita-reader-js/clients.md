---
type: Part
title: "module ikarita-reader-js::clients"
description: "The packages that the code gives a value of the environment, a key or an address: they are the client of something outside (35c)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::clients`

# module `ikarita-reader-js::clients`

- Kind: module
- Code: [`crates/reader-js/src/clients.rs`](../../../../crates/reader-js/src/clients.rs)

## What it does

> The packages that the code gives a value of the environment, a key or an address: they are the client of something outside (35c).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/clients.rs:3`](../../../../crates/reader-js/src/clients.rs#L3)
- [module `ikarita-reader-js::env`](env.md) · approximate · path in the code · [`crates/reader-js/src/clients.rs:56`](../../../../crates/reader-js/src/clients.rs#L56)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/clients.rs:6`](../../../../crates/reader-js/src/clients.rs#L6)
- [module `ikarita-reader-js::tsconfig`](tsconfig.md) · approximate · `use` line · [`crates/reader-js/src/clients.rs:7`](../../../../crates/reader-js/src/clients.rs#L7)

Indirect: 39 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · path in the code · [`crates/reader-js/src/blocks.rs:149`](../../../../crates/reader-js/src/blocks.rs#L149)
- [module `ikarita-reader-js::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/way.rs:12`](../../../../crates/reader-js/src/request/steps/way.rs#L12)

Indirect: 27 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__blocks["module blocks"]
  crate__ikarita_reader_js__clients["module clients"]:::this
  crate__ikarita_reader_js__env["module env"]
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__request["module request"]
  crate__ikarita_reader_js__tsconfig["module tsconfig"]
  crate__ikarita_reader_js__blocks -.-> crate__ikarita_reader_js__clients
  crate__ikarita_reader_js__clients -.-> crate__ikarita_model
  crate__ikarita_reader_js__clients -.-> crate__ikarita_reader_js__env
  crate__ikarita_reader_js__clients -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__clients -.-> crate__ikarita_reader_js__tsconfig
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__clients
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
