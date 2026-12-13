---
type: Part
title: "module ikarita-reader-wrangler::json"
description: "The parse of `wrangler.json` and `wrangler.jsonc` (06a, \"The parse\"): JSON with `//` and `/* */` comments and with a trailing comma after the last item of a list or an object, and no other extension."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::json`

# module `ikarita-reader-wrangler::json`

- Kind: module
- Code: [`crates/reader-wrangler/src/json.rs`](../../../../crates/reader-wrangler/src/json.rs)

## What it does

> The parse of `wrangler.json` and `wrangler.jsonc` (06a, "The parse"):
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

- [module `ikarita-reader-wrangler::tree`](tree.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-wrangler/src/json.rs:15`](../../../../crates/reader-wrangler/src/json.rs#L15)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_wrangler__json["module json"]:::this
  crate__ikarita_reader_wrangler__tree["module tree"]
  crate__ikarita_reader_wrangler__json -.-> crate__ikarita_reader_wrangler__tree
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_reader_wrangler__tree["module tree"]:::outside
  subgraph crate__ikarita_reader_wrangler__json ["module json"]
    crate__ikarita_reader_wrangler__json__scan["module scan"]
  end
  crate__ikarita_reader_wrangler__json__scan -.-> crate__ikarita_reader_wrangler__tree
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-wrangler::json::scan`](json/scan.md) · The scanner of the JSON parser: white space, comments, and the values that hold no other value (texts, numbers, `true`, `false`, `null`). · uses 1, used by 0
