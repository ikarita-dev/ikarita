---
type: Part
title: "module ikarita-reader-wrangler::json::scan"
description: "The scanner of the JSON parser: white space, comments, and the values that hold no other value (texts, numbers, `true`, `false`, `null`)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-wrangler`](../../ikarita-reader-wrangler.md) › [module `ikarita-reader-wrangler::json`](../json.md) › module `ikarita-reader-wrangler::json::scan`

# module `ikarita-reader-wrangler::json::scan`

- Kind: module
- Code: [`crates/reader-wrangler/src/json/scan.rs`](../../../../../crates/reader-wrangler/src/json/scan.rs)

## What it does

> The scanner of the JSON parser: white space, comments, and the values
> that hold no other value (texts, numbers, `true`, `false`, `null`).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-wrangler::tree`](../tree.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/json/scan.rs:4`](../../../../../crates/reader-wrangler/src/json/scan.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_wrangler__json__scan["module scan"]:::this
  crate__ikarita_reader_wrangler__tree["module tree"]:::outside
  crate__ikarita_reader_wrangler__json__scan -.-> crate__ikarita_reader_wrangler__tree
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
