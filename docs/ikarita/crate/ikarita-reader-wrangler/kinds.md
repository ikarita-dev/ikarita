---
type: Part
title: "module ikarita-reader-wrangler::kinds"
description: "The kinds of the parts of the Wrangler reader (02a, D204): each data store, with the role data and its word, and the two jobs (21c)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::kinds`

# module `ikarita-reader-wrangler::kinds`

- Kind: module
- Code: [`crates/reader-wrangler/src/kinds.rs`](../../../../crates/reader-wrangler/src/kinds.rs)

## What it does

> The kinds of the parts of the Wrangler reader (02a, D204): each data
> store, with the role data and its word, and the two jobs (21c).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/kinds.rs:4`](../../../../crates/reader-wrangler/src/kinds.rs#L4)

## Used by

- [module `ikarita-reader-wrangler::jobs`](jobs.md) · approximate · `use` line · [`crates/reader-wrangler/src/jobs.rs:16`](../../../../crates/reader-wrangler/src/jobs.rs#L16)
- [module `ikarita-reader-wrangler::parts`](parts.md) · approximate · `use` line · [`crates/reader-wrangler/src/parts.rs:13`](../../../../crates/reader-wrangler/src/parts.rs#L13)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_wrangler__jobs["module jobs"]
  crate__ikarita_reader_wrangler__kinds["module kinds"]:::this
  crate__ikarita_reader_wrangler__parts["module parts"]
  crate__ikarita_reader_wrangler__jobs -.-> crate__ikarita_reader_wrangler__kinds
  crate__ikarita_reader_wrangler__kinds -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__kinds
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
