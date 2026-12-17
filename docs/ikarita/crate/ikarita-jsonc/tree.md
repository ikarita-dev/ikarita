---
type: Part
title: "module ikarita-jsonc::tree"
description: "The tree of values of one configuration file (06a, \"The parse\"): the same shape for TOML, JSON and JSONC, with the line of each key and of each value."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-jsonc`](../ikarita-jsonc.md) › module `ikarita-jsonc::tree`

# module `ikarita-jsonc::tree`

- Kind: module
- Code: [`crates/jsonc/src/tree.rs`](../../../../crates/jsonc/src/tree.rs)

## What it does

> The tree of values of one configuration file (06a, "The parse"): the
> same shape for TOML, JSON and JSONC, with the line of each key and of
> each value. A reader reads only this tree, never the parser types.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-jsonc::json`](json.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/jsonc/src/json.rs:16`](../../../../crates/jsonc/src/json.rs#L16)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc__json["module json"]
  crate__ikarita_jsonc__tree["module tree"]:::this
  crate__ikarita_jsonc__json -.-> crate__ikarita_jsonc__tree
  classDef this stroke-width:3px
```
