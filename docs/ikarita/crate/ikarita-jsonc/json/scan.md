---
type: Part
title: "module ikarita-jsonc::json::scan"
description: "The scanner of the JSON parser: white space, comments, and the values that hold no other value (texts, numbers, `true`, `false`, `null`)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-jsonc`](../../ikarita-jsonc.md) › [module `ikarita-jsonc::json`](../json.md) › module `ikarita-jsonc::json::scan`

# module `ikarita-jsonc::json::scan`

- Kind: module
- Code: [`crates/jsonc/src/json/scan.rs`](../../../../../crates/jsonc/src/json/scan.rs)

## What it does

> The scanner of the JSON parser: white space, comments, and the values
> that hold no other value (texts, numbers, `true`, `false`, `null`).

## Entry points and pages

None.

## Uses

- [module `ikarita-jsonc::tree`](../tree.md) · approximate · `use` line, path in the code · [`crates/jsonc/src/json/scan.rs:4`](../../../../../crates/jsonc/src/json/scan.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc__json__scan["module scan"]:::this
  crate__ikarita_jsonc__tree["module tree"]:::outside
  crate__ikarita_jsonc__json__scan -.-> crate__ikarita_jsonc__tree
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
