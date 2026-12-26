---
type: Part
title: "module ikarita-reader-js::read_calls"
description: "The calls of one file that read files (28a, \"How a reader finds a content folder\"; D505): the path of each call, as far as it is a fixed text."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::read_calls`

# module `ikarita-reader-js::read_calls`

- Kind: module
- Code: [`crates/reader-js/src/read_calls.rs`](../../../../crates/reader-js/src/read_calls.rs)

## What it does

> The calls of one file that read files (28a, "How a reader finds a content folder"; D505): the path of each call, as far as it is a fixed text.
>
> A path goes through `path.join`, templates, `+` and the bindings of
> the same file, at most 4 names, as an address does (22a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::address`](address.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-js/src/read_calls.rs:11`](../../../../crates/reader-js/src/read_calls.rs#L11)
- [module `ikarita-reader-js::literal`](literal.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/read_calls/path.rs:158`](../../../../crates/reader-js/src/read_calls/path.rs#L158)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-js/src/read_calls.rs:12`](../../../../crates/reader-js/src/read_calls.rs#L12)

Indirect: 40 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::parse`](parse.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:92`](../../../../crates/reader-js/src/parse.rs#L92)
- [module `ikarita-reader-js::reads`](reads.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/reads.rs:13`](../../../../crates/reader-js/src/reads.rs#L13)

Indirect: 27 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__address["module address"]
  crate__ikarita_reader_js__literal["module literal"]
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__read_Ucalls["module read_calls"]:::this
  crate__ikarita_reader_js__reads["module reads"]
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__read_Ucalls
  crate__ikarita_reader_js__read_Ucalls -.-> crate__ikarita_reader_js__address
  crate__ikarita_reader_js__read_Ucalls -.-> crate__ikarita_reader_js__literal
  crate__ikarita_reader_js__read_Ucalls -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__reads -.-> crate__ikarita_reader_js__read_Ucalls
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 3 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_js__address["module address"]:::outside
  crate__ikarita_reader_js__literal["module literal"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  subgraph crate__ikarita_reader_js__read_Ucalls ["module read_calls"]
    crate__ikarita_reader_js__read_Ucalls__names["module names"]
    crate__ikarita_reader_js__read_Ucalls__path["module path"]
  end
  crate__ikarita_reader_js__read_Ucalls__names -.-> crate__ikarita_reader_js__address
  crate__ikarita_reader_js__read_Ucalls__names -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__read_Ucalls__path -.-> crate__ikarita_reader_js__address
  crate__ikarita_reader_js__read_Ucalls__path -.-> crate__ikarita_reader_js__literal
  crate__ikarita_reader_js__read_Ucalls__path -.-> crate__ikarita_reader_js__parse
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::read_calls::names`](read_calls/names.md) · The names of a file that come from the modules `fs`, `path` and `astro/loaders`, by `import`, `require` and `import()` (28a). · uses 2, used by 0
- [module `ikarita-reader-js::read_calls::path`](read_calls/path.md) · The path of an expression, as far as the code fixes it (28a): a string, a template, `+`, `path.join`, `path.resolve` and the names of the same file. · uses 3, used by 0
