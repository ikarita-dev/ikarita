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

None.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:23`](../../../../crates/model/src/boundary.rs#L23)
- [module `ikarita-model::code_files`](code_files.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/code_files.rs:8`](../../../../crates/model/src/code_files.rs#L8)
- [module `ikarita-model::parse_units`](parse_units.md) · approximate · `use` line, path in the code · [`crates/model/src/parse_units.rs:8`](../../../../crates/model/src/parse_units.rs#L8)
- [module `ikarita-model::runner`](runner.md) · approximate · `use` line · [`crates/model/src/runner.rs:6`](../../../../crates/model/src/runner.rs#L6)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__code_Ufiles["module code_files"]
  crate__ikarita_model__parse["module parse"]:::this
  crate__ikarita_model__parse_Uunits["module parse_units"]
  crate__ikarita_model__runner["module runner"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__parse
  crate__ikarita_model__code_Ufiles -.-> crate__ikarita_model__parse
  crate__ikarita_model__parse_Uunits -.-> crate__ikarita_model__parse
  crate__ikarita_model__runner -.-> crate__ikarita_model__parse
  classDef this stroke-width:3px
```
