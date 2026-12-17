---
type: Part
title: "module ikarita-reader-wrangler::toml"
description: "The parse of `wrangler.toml` (06a, \"The parse\"): TOML 1.0 with `toml_edit`, in its form that keeps the span of each key and value."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::toml`

# module `ikarita-reader-wrangler::toml`

- Kind: module
- Code: [`crates/reader-wrangler/src/toml.rs`](../../../../crates/reader-wrangler/src/toml.rs)

## What it does

> The parse of `wrangler.toml` (06a, "The parse"): TOML 1.0 with
> `toml_edit`, in its form that keeps the span of each key and value.
> `toml_edit` refuses two equal keys and limits the depth of nesting, so
> a hostile file gives a parse error, not a deep recursion here.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/toml.rs:10`](../../../../crates/reader-wrangler/src/toml.rs#L10)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_reader_wrangler__toml["module toml"]:::this
  crate__ikarita_reader_wrangler__toml -.-> crate__ikarita_jsonc
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
