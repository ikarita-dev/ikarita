---
type: Part
title: "module ikarita-reader-wrangler::parts"
description: "The part of each data store (06b): the label, the stable name with its qualifier, `code`, the facts and the shared names."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::parts`

# module `ikarita-reader-wrangler::parts`

- Kind: module
- Code: [`crates/reader-wrangler/src/parts.rs`](../../../../crates/reader-wrangler/src/parts.rs)

## What it does

> The part of each data store (06b): the label, the stable name with its
> qualifier, `code`, the facts and the shared names.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/parts.rs:7`](../../../../crates/reader-wrangler/src/parts.rs#L7)
- [module `ikarita-reader-wrangler::entry`](entry.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/parts.rs:11`](../../../../crates/reader-wrangler/src/parts.rs#L11)
- [module `ikarita-reader-wrangler::files`](files.md) · approximate · `use` line · [`crates/reader-wrangler/src/parts.rs:12`](../../../../crates/reader-wrangler/src/parts.rs#L12)
- [module `ikarita-reader-wrangler::kinds`](kinds.md) · approximate · `use` line · [`crates/reader-wrangler/src/parts.rs:13`](../../../../crates/reader-wrangler/src/parts.rs#L13)
- [module `ikarita-reader-wrangler::stores`](stores.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/parts.rs:14`](../../../../crates/reader-wrangler/src/parts.rs#L14)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_wrangler__entry["module entry"]
  crate__ikarita_reader_wrangler__files["module files"]
  crate__ikarita_reader_wrangler__kinds["module kinds"]
  crate__ikarita_reader_wrangler__parts["module parts"]:::this
  crate__ikarita_reader_wrangler__stores["module stores"]
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__entry
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__files
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__kinds
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__stores
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
