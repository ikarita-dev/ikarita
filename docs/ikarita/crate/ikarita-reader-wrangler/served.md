---
type: Part
title: "module ikarita-reader-wrangler::served"
description: "The website that a Worker serves (19d, \"The fact\"; 06a): `main` and the served folder of each scope, with the place of the key of the folder."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::served`

# module `ikarita-reader-wrangler::served`

- Kind: module
- Code: [`crates/reader-wrangler/src/served.rs`](../../../../crates/reader-wrangler/src/served.rs)

## What it does

> The website that a Worker serves (19d, "The fact"; 06a): `main` and the
> served folder of each scope, with the place of the key of the folder.
> An environment with no `main` or no served folder takes the one of the
> top level, as Wrangler does.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/served.rs:6`](../../../../crates/reader-wrangler/src/served.rs#L6)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/served.rs:7`](../../../../crates/reader-wrangler/src/served.rs#L7)
- [module `ikarita-reader-wrangler::broken`](broken.md) · approximate · `use` line · [`crates/reader-wrangler/src/served.rs:9`](../../../../crates/reader-wrangler/src/served.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_wrangler__broken["module broken"]
  crate__ikarita_reader_wrangler__served["module served"]:::this
  crate__ikarita_reader_wrangler__served -.-> crate__ikarita_jsonc
  crate__ikarita_reader_wrangler__served -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__served -.-> crate__ikarita_reader_wrangler__broken
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
