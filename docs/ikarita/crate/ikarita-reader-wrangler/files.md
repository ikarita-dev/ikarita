---
type: Part
title: "module ikarita-reader-wrangler::files"
description: "How the reader finds its files (06a): the candidates, the skipped folders, and the one Wrangler file of each folder."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::files`

# module `ikarita-reader-wrangler::files`

- Kind: module
- Code: [`crates/reader-wrangler/src/files.rs`](../../../../crates/reader-wrangler/src/files.rs)

## What it does

> How the reader finds its files (06a): the candidates, the skipped
> folders, and the one Wrangler file of each folder.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-wrangler::jobs`](jobs.md) · approximate · `use` line · [`crates/reader-wrangler/src/jobs.rs:15`](../../../../crates/reader-wrangler/src/jobs.rs#L15)
- [module `ikarita-reader-wrangler::parts`](parts.md) · approximate · `use` line · [`crates/reader-wrangler/src/parts.rs:12`](../../../../crates/reader-wrangler/src/parts.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_wrangler__files["module files"]:::this
  crate__ikarita_reader_wrangler__jobs["module jobs"]
  crate__ikarita_reader_wrangler__parts["module parts"]
  crate__ikarita_reader_wrangler__jobs -.-> crate__ikarita_reader_wrangler__files
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__files
  classDef this stroke-width:3px
```
