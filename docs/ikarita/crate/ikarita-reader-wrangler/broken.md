---
type: Part
title: "module ikarita-reader-wrangler::broken"
description: "Says what is wrong in a Wrangler file and at which line, so one broken file takes only its own parts from the map."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::broken`

# module `ikarita-reader-wrangler::broken`

- Kind: module
- Code: [`crates/reader-wrangler/src/broken.rs`](../../../../crates/reader-wrangler/src/broken.rs)

## What it does

The description file:

> Says what is wrong in a Wrangler file and at which line, so one broken file takes only its own parts from the map.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 9625c8f.

The doc comment:

> Why one Wrangler file cannot be read (06a, "Errors"): it takes only its
> own data stores, jobs and folders from the map.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/broken.rs:4`](../../../../crates/reader-wrangler/src/broken.rs#L4)

## Used by

- [module `ikarita-reader-wrangler::entry`](entry.md) · approximate · path in the code · [`crates/reader-wrangler/src/entry.rs:181`](../../../../crates/reader-wrangler/src/entry.rs#L181)
- [module `ikarita-reader-wrangler::fields`](fields.md) · approximate · `use` line · [`crates/reader-wrangler/src/fields.rs:9`](../../../../crates/reader-wrangler/src/fields.rs#L9)
- [module `ikarita-reader-wrangler::served`](served.md) · approximate · `use` line · [`crates/reader-wrangler/src/served.rs:9`](../../../../crates/reader-wrangler/src/served.rs#L9)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_wrangler__broken["module broken"]:::this
  crate__ikarita_reader_wrangler__entry["module entry"]
  crate__ikarita_reader_wrangler__fields["module fields"]
  crate__ikarita_reader_wrangler__served["module served"]
  crate__ikarita_reader_wrangler__broken -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__entry -.-> crate__ikarita_reader_wrangler__broken
  crate__ikarita_reader_wrangler__fields -.-> crate__ikarita_reader_wrangler__broken
  crate__ikarita_reader_wrangler__served -.-> crate__ikarita_reader_wrangler__broken
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
