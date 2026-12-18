---
type: Part
title: "module ikarita-reader-wrangler::routes"
description: "The hosts of the routes of a Wrangler file (22a, \"The hosts of the Wrangler routes\"; D307): each pattern of `route` and `routes` of each scope gives the host before its first `/`, with the `main` of the scope."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::routes`

# module `ikarita-reader-wrangler::routes`

- Kind: module
- Code: [`crates/reader-wrangler/src/routes.rs`](../../../../crates/reader-wrangler/src/routes.rs)

## What it does

> The hosts of the routes of a Wrangler file (22a, "The hosts of the
> Wrangler routes"; D307): each pattern of `route` and `routes` of each
> scope gives the host before its first `/`, with the `main` of the
> scope. A pattern with `*` in its host gives no host, and keeps the
> entry of 06a. `workers_dev` names no host.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/routes.rs:7`](../../../../crates/reader-wrangler/src/routes.rs#L7)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/routes.rs:8`](../../../../crates/reader-wrangler/src/routes.rs#L8)

## Used by

- [module `ikarita-reader-wrangler::entry`](entry.md) · approximate · path in the code · [`crates/reader-wrangler/src/entry.rs:176`](../../../../crates/reader-wrangler/src/entry.rs#L176)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_wrangler__entry["module entry"]
  crate__ikarita_reader_wrangler__routes["module routes"]:::this
  crate__ikarita_reader_wrangler__entry -.-> crate__ikarita_reader_wrangler__routes
  crate__ikarita_reader_wrangler__routes -.-> crate__ikarita_jsonc
  crate__ikarita_reader_wrangler__routes -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
