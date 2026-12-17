---
type: Part
title: "module ikarita-jsonc::json"
description: "The parse of JSON and JSONC (06a, \"The parse\"), for example `wrangler.jsonc`, `package.json` and `tsconfig.json` (19a): JSON with `//` and `/* */` comments and with a trailing comma after the last item of a list or an object, and no other extension."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-jsonc`](../ikarita-jsonc.md) › module `ikarita-jsonc::json`

# module `ikarita-jsonc::json`

- Kind: module
- Code: [`crates/jsonc/src/json.rs`](../../../../crates/jsonc/src/json.rs)

## What it does

> The parse of JSON and JSONC (06a, "The parse"), for example
> `wrangler.jsonc`, `package.json` and `tsconfig.json` (19a):
> JSON with `//` and `/* */` comments and with a trailing comma after the
> last item of a list or an object, and no other extension. In an object
> with two equal keys, the last key wins.
>
> The parser keeps the line of each key and value. It does not recurse:
> the open lists and objects are on a stack of its own, which `DEPTH`
> limits, so a hostile file gives a parse error, never a stack overflow.

## Entry points and pages

None.

## Uses

- [module `ikarita-jsonc::tree`](tree.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/jsonc/src/json.rs:16`](../../../../crates/jsonc/src/json.rs#L16)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc__json["module json"]:::this
  crate__ikarita_jsonc__tree["module tree"]
  crate__ikarita_jsonc__json -.-> crate__ikarita_jsonc__tree
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_jsonc__tree["module tree"]:::outside
  subgraph crate__ikarita_jsonc__json ["module json"]
    crate__ikarita_jsonc__json__scan["module scan"]
  end
  crate__ikarita_jsonc__json__scan -.-> crate__ikarita_jsonc__tree
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-jsonc::json::scan`](json/scan.md) · The scanner of the JSON parser: white space, comments, and the values that hold no other value (texts, numbers, `true`, `false`, `null`). · uses 1, used by 0
