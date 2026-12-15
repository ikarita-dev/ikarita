---
type: Part
title: "module ikarita-model::parse"
description: "The parse child (03e, \"The parse child\"; D156, D163): a reader sends the work of its parse as requests, and gets the replies."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::parse`

# module `ikarita-model::parse`

- Kind: module
- Code: [`crates/model/src/parse.rs`](../../../../crates/model/src/parse.rs)

## What it does

> The parse child (03e, "The parse child"; D156, D163): a reader sends
> the work of its parse as requests, and gets the replies. The runner of
> the tool sends them to a child process, the tool itself; with no
> runner of a child (a library caller, the tests of a crate), the reader
> serves its own requests in its process, with the same code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:16`](../../../../crates/model/src/boundary.rs#L16)
- [module `ikarita-model::runner`](runner.md) · approximate · `use` line · [`crates/model/src/runner.rs:7`](../../../../crates/model/src/runner.rs#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__parse["module parse"]:::this
  crate__ikarita_model__runner["module runner"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__parse
  crate__ikarita_model__runner -.-> crate__ikarita_model__parse
  classDef this stroke-width:3px
```
