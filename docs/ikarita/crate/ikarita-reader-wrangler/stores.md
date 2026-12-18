---
type: Part
title: "module ikarita-reader-wrangler::stores"
description: "Which entries are one data store (06b): the binding sets, their representatives, the identity of each entry, and the steps that put each entry in exactly one data store."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::stores`

# module `ikarita-reader-wrangler::stores`

- Kind: module
- Code: [`crates/reader-wrangler/src/stores.rs`](../../../../crates/reader-wrangler/src/stores.rs)

## What it does

> Which entries are one data store (06b): the binding sets, their
> representatives, the identity of each entry, and the steps that put
> each entry in exactly one data store.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/stores.rs:7`](../../../../crates/reader-wrangler/src/stores.rs#L7)
- [module `ikarita-reader-wrangler::entry`](entry.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/stores.rs:9`](../../../../crates/reader-wrangler/src/stores.rs#L9)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-wrangler::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/parts.rs:14`](../../../../crates/reader-wrangler/src/parts.rs#L14)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_wrangler__entry["module entry"]
  crate__ikarita_reader_wrangler__parts["module parts"]
  crate__ikarita_reader_wrangler__stores["module stores"]:::this
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__stores
  crate__ikarita_reader_wrangler__stores -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__stores -.-> crate__ikarita_reader_wrangler__entry
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
