---
type: Part
title: "module ikarita-reader-wrangler::jobs"
description: "The jobs of a Wrangler file (21c): one cron trigger for each file with a cron, one queue consumer for each file with a consumer, their facts, the relation `consumes` to each queue, and the code that each job runs as a `RunsFact` for the core."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::jobs`

# module `ikarita-reader-wrangler::jobs`

- Kind: module
- Code: [`crates/reader-wrangler/src/jobs.rs`](../../../../crates/reader-wrangler/src/jobs.rs)

## What it does

> The jobs of a Wrangler file (21c): one cron trigger for each file with
> a cron, one queue consumer for each file with a consumer, their facts,
> the relation `consumes` to each queue, and the code that each job runs
> as a `RunsFact` for the core.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/jobs.rs:9`](../../../../crates/reader-wrangler/src/jobs.rs#L9)
- [module `ikarita-reader-wrangler::entry`](entry.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/jobs.rs:13`](../../../../crates/reader-wrangler/src/jobs.rs#L13)
- [module `ikarita-reader-wrangler::fields`](fields.md) · approximate · `use` line · [`crates/reader-wrangler/src/jobs.rs:14`](../../../../crates/reader-wrangler/src/jobs.rs#L14)
- [module `ikarita-reader-wrangler::files`](files.md) · approximate · `use` line · [`crates/reader-wrangler/src/jobs.rs:15`](../../../../crates/reader-wrangler/src/jobs.rs#L15)
- [module `ikarita-reader-wrangler::kinds`](kinds.md) · approximate · `use` line · [`crates/reader-wrangler/src/jobs.rs:16`](../../../../crates/reader-wrangler/src/jobs.rs#L16)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_wrangler__entry["module entry"]
  crate__ikarita_reader_wrangler__fields["module fields"]
  crate__ikarita_reader_wrangler__files["module files"]
  crate__ikarita_reader_wrangler__jobs["module jobs"]:::this
  crate__ikarita_reader_wrangler__kinds["module kinds"]
  crate__ikarita_reader_wrangler__jobs -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__jobs -.-> crate__ikarita_reader_wrangler__entry
  crate__ikarita_reader_wrangler__jobs -.-> crate__ikarita_reader_wrangler__fields
  crate__ikarita_reader_wrangler__jobs -.-> crate__ikarita_reader_wrangler__files
  crate__ikarita_reader_wrangler__jobs -.-> crate__ikarita_reader_wrangler__kinds
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
