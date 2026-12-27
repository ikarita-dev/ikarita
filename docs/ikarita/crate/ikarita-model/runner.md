---
type: Part
title: "module ikarita-model::runner"
description: "The outside commands of a reader and the errors of a reader (03a): the `CommandRunner`, its output and its errors, and `ReaderError`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::runner`

# module `ikarita-model::runner`

- Kind: module
- Code: [`crates/model/src/runner.rs`](../../../../crates/model/src/runner.rs)

## What it does

> The outside commands of a reader and the errors of a reader (03a):
> the `CommandRunner`, its output and its errors, and `ReaderError`.
> The runner itself is in the exec crate (03e).

## Entry points and pages

None.

## Uses

- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/runner.rs:5`](../../../../crates/model/src/runner.rs#L5)
- [module `ikarita-model::parse`](parse.md) · approximate · `use` line · [`crates/model/src/runner.rs:6`](../../../../crates/model/src/runner.rs#L6)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line · [`crates/model/src/runner.rs:7`](../../../../crates/model/src/runner.rs#L7)
- [module `ikarita-model::values`](values.md) · approximate · `use` line · [`crates/model/src/runner.rs:8`](../../../../crates/model/src/runner.rs#L8)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line, path in the code · [`crates/model/src/boundary.rs:27`](../../../../crates/model/src/boundary.rs#L27)
- [module `ikarita-model::code_files`](code_files.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/model/src/code_files.rs:9`](../../../../crates/model/src/code_files.rs#L9)
- [module `ikarita-model::parse_units`](parse_units.md) · approximate · `use` line, path in the code · [`crates/model/src/parse_units.rs:7`](../../../../crates/model/src/parse_units.rs#L7)
- [module `ikarita-model::stack`](stack.md) · approximate · `use` line, path in the code · [`crates/model/src/stack.rs:5`](../../../../crates/model/src/stack.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__code_Ufiles["module code_files"]
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__parse["module parse"]
  crate__ikarita_model__parse_Uunits["module parse_units"]
  crate__ikarita_model__runner["module runner"]:::this
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__stack["module stack"]
  crate__ikarita_model__values["module values"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__runner
  crate__ikarita_model__code_Ufiles -.-> crate__ikarita_model__runner
  crate__ikarita_model__parse_Uunits -.-> crate__ikarita_model__runner
  crate__ikarita_model__runner -.-> crate__ikarita_model__map
  crate__ikarita_model__runner -.-> crate__ikarita_model__parse
  crate__ikarita_model__runner -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__runner -.-> crate__ikarita_model__values
  crate__ikarita_model__stack -.-> crate__ikarita_model__runner
  classDef this stroke-width:3px
```
