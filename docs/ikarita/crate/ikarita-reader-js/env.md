---
type: Part
title: "module ikarita-reader-js::env"
description: "The environment variables that a file reads with a fixed name (21a, \"VariableFact\"): the name, never its value."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::env`

# module `ikarita-reader-js::env`

- Kind: module
- Code: [`crates/reader-js/src/env.rs`](../../../../crates/reader-js/src/env.rs)

## What it does

> The environment variables that a file reads with a fixed name (21a,
> "VariableFact"): the name, never its value. The walk of `parse` gives
> each node to `node`; the forms are those of the table of 21a.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/env.rs:8`](../../../../crates/reader-js/src/env.rs#L8)

Indirect: 42 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::address`](address.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/address/head.rs:96`](../../../../crates/reader-js/src/address/head.rs#L96)
- [module `ikarita-reader-js::clients`](clients.md) · approximate · path in the code · [`crates/reader-js/src/clients.rs:56`](../../../../crates/reader-js/src/clients.rs#L56)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parse.rs:11`](../../../../crates/reader-js/src/parse.rs#L11)

Indirect: 26 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__address["module address"]
  crate__ikarita_reader_js__clients["module clients"]
  crate__ikarita_reader_js__env["module env"]:::this
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__address -.-> crate__ikarita_reader_js__env
  crate__ikarita_reader_js__clients -.-> crate__ikarita_reader_js__env
  crate__ikarita_reader_js__env -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__env
  classDef this stroke-width:3px
```
