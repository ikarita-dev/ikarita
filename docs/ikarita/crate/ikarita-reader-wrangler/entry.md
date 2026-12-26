---
type: Part
title: "module ikarita-reader-wrangler::entry"
description: "The entries of a Wrangler file (06a, \"The keys that the reader reads\"): one item of one list of a kind, in one scope, and the lists with their fields."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::entry`

# module `ikarita-reader-wrangler::entry`

- Kind: module
- Code: [`crates/reader-wrangler/src/entry.rs`](../../../../crates/reader-wrangler/src/entry.rs)

## What it does

> The entries of a Wrangler file (06a, "The keys that the reader
> reads"): one item of one list of a kind, in one scope, and the lists
> with their fields.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/entry.rs:5`](../../../../crates/reader-wrangler/src/entry.rs#L5)
- [module `ikarita-reader-wrangler::broken`](broken.md) · approximate · path in the code · [`crates/reader-wrangler/src/entry.rs:181`](../../../../crates/reader-wrangler/src/entry.rs#L181)
- [module `ikarita-reader-wrangler::routes`](routes.md) · approximate · path in the code · [`crates/reader-wrangler/src/entry.rs:180`](../../../../crates/reader-wrangler/src/entry.rs#L180)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-wrangler::fields`](fields.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/fields.rs:10`](../../../../crates/reader-wrangler/src/fields.rs#L10)
- [module `ikarita-reader-wrangler::jobs`](jobs.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/jobs.rs:13`](../../../../crates/reader-wrangler/src/jobs.rs#L13)
- [module `ikarita-reader-wrangler::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/parts.rs:11`](../../../../crates/reader-wrangler/src/parts.rs#L11)
- [module `ikarita-reader-wrangler::stores`](stores.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/stores.rs:9`](../../../../crates/reader-wrangler/src/stores.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_wrangler__broken["module broken"]
  crate__ikarita_reader_wrangler__entry["module entry"]:::this
  crate__ikarita_reader_wrangler__fields["module fields"]
  crate__ikarita_reader_wrangler__jobs["module jobs"]
  crate__ikarita_reader_wrangler__parts["module parts"]
  crate__ikarita_reader_wrangler__routes["module routes"]
  crate__ikarita_reader_wrangler__stores["module stores"]
  crate__ikarita_reader_wrangler__entry -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__entry -.-> crate__ikarita_reader_wrangler__broken
  crate__ikarita_reader_wrangler__entry -.-> crate__ikarita_reader_wrangler__routes
  crate__ikarita_reader_wrangler__fields -.-> crate__ikarita_reader_wrangler__entry
  crate__ikarita_reader_wrangler__jobs -.-> crate__ikarita_reader_wrangler__entry
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__entry
  crate__ikarita_reader_wrangler__stores -.-> crate__ikarita_reader_wrangler__entry
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
