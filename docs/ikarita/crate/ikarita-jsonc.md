---
type: Part
title: "crate ikarita-jsonc"
description: "The parser of JSON and JSONC of the readers: comments, a trailing comma, the line of each key, and no recursion."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-jsonc`

# crate `ikarita-jsonc`

- Kind: crate
- Output: library
- Code: [`crates/jsonc/src/lib.rs`](../../../crates/jsonc/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The parser of JSON and JSONC of the readers: comments, a trailing comma, the line of each key, and no recursion.

The doc comment:

> The parser of JSON and JSONC of the readers (06a, "The parse"; 19a):
> JSON with `//` and `/* */` comments and a trailing comma, into a tree
> of values with the line of each key and of each value. The Wrangler
> reader and the TypeScript and JavaScript reader use it; the Wrangler
> reader also makes the same tree from TOML.

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `ikarita-reader-js`](ikarita-reader-js.md) · exact · Cargo dependency, and 5 relations of parts inside · [`crates/reader-js/Cargo.toml:11`](../../../crates/reader-js/Cargo.toml#L11)
- [crate `ikarita-reader-php`](ikarita-reader-php.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/reader-php/Cargo.toml:11`](../../../crates/reader-php/Cargo.toml#L11)
- [crate `ikarita-reader-wrangler`](ikarita-reader-wrangler.md) · exact · Cargo dependency, `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-wrangler/Cargo.toml:11`](../../../crates/reader-wrangler/Cargo.toml#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::this
  crate__ikarita_reader_js("crate ikarita-reader-js · library")
  crate__ikarita_reader_php("crate ikarita-reader-php · library")
  crate__ikarita_reader_wrangler("crate ikarita-reader-wrangler · library")
  crate__ikarita_reader_js --> crate__ikarita_jsonc
  crate__ikarita_reader_php --> crate__ikarita_jsonc
  crate__ikarita_reader_wrangler --> crate__ikarita_jsonc
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph crate__ikarita_jsonc ["crate ikarita-jsonc · library"]
    crate__ikarita_jsonc__json["module json"]
    crate__ikarita_jsonc__tree["module tree"]
  end
  crate__ikarita_jsonc__json -.-> crate__ikarita_jsonc__tree
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-jsonc::json`](ikarita-jsonc/json.md) · The parse of JSON and JSONC (06a, "The parse"), for example `wrangler.jsonc`, `package.json` and `tsconfig.json` (19a): JSON with `//` and `/* */` comments and with a trailing comma after the last item of a list or an object, and no other extension. · uses 1, used by 0

### Row 2

- [module `ikarita-jsonc::tree`](ikarita-jsonc/tree.md) · The tree of values of one configuration file (06a, "The parse"): the same shape for TOML, JSON and JSONC, with the line of each key and of each value. · uses 0, used by 1
