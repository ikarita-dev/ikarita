---
type: Part
title: "module ikarita-reader-wrangler::tree"
description: "The tree of values of one Wrangler file (06a, \"The parse\"): the same shape for TOML, JSON and JSONC, with the line of each key and of each value."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::tree`

# module `ikarita-reader-wrangler::tree`

- Kind: module
- Code: [`crates/reader-wrangler/src/tree.rs`](../../../../crates/reader-wrangler/src/tree.rs)

## What it does

> The tree of values of one Wrangler file (06a, "The parse"): the same
> shape for TOML, JSON and JSONC, with the line of each key and of each
> value. The reader reads only this tree, never the parser types.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-wrangler::fields`](fields.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/fields.rs:10`](../../../../crates/reader-wrangler/src/fields.rs#L10)
- [module `ikarita-reader-wrangler::json`](json.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-wrangler/src/json.rs:15`](../../../../crates/reader-wrangler/src/json.rs#L15)
- [module `ikarita-reader-wrangler::toml`](toml.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/toml.rs:10`](../../../../crates/reader-wrangler/src/toml.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_wrangler__fields["module fields"]
  crate__ikarita_reader_wrangler__json["module json"]
  crate__ikarita_reader_wrangler__toml["module toml"]
  crate__ikarita_reader_wrangler__tree["module tree"]:::this
  crate__ikarita_reader_wrangler__fields -.-> crate__ikarita_reader_wrangler__tree
  crate__ikarita_reader_wrangler__json -.-> crate__ikarita_reader_wrangler__tree
  crate__ikarita_reader_wrangler__toml -.-> crate__ikarita_reader_wrangler__tree
  classDef this stroke-width:3px
```
